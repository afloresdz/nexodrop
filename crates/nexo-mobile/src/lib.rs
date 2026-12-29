//! El motor visto desde una app de móvil. La app manda órdenes y recibe el estado en JSON, con la
//! misma forma que en el escritorio; lo que solo sabe hacer el sistema del móvil lo aporta [`Phone`].

#[cfg(target_os = "android")]
mod android;

use std::{fs::File, io, path::PathBuf, sync::Arc, time::Duration};

use nexo_core::{
    AudioRouter, ClipContent, ClipRead, Clipboard, DeviceId, DevicePrefs, Event, Form, Headset, Host, Nexo, Options,
    PromptKind, Shared, UpdateStage, Visibility, normalize_address, update,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::runtime::Runtime;

/// Lo que hace el sistema del móvil. Se llama desde hilos del motor.
pub trait Phone: Send + Sync + 'static {
    /// Algo ha cambiado: conviene volver a pedir el estado.
    fn changed(&self);
    fn event(&self, event: Value);
    fn battery(&self) -> Option<(u8, bool)>;
    fn write_text(&self, text: &str) -> io::Result<()>;
    fn write_image(&self, png: &[u8]) -> io::Result<()>;
    /// Abre un archivo que presta otra app.
    fn open(&self, uri: &str) -> io::Result<File>;
    fn headsets(&self) -> io::Result<Vec<Headset>>;
    fn connect(&self, address: &str) -> io::Result<()>;
    fn disconnect(&self, address: &str) -> io::Result<()>;
    fn playing(&self) -> bool;
    fn in_call(&self) -> bool;
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub data_dir: PathBuf,
    pub downloads: PathBuf,
    pub name: String,
    /// Marca y modelo. No sale del móvil: solo sirve para elegir el dibujo.
    pub model: String,
    pub tablet: bool,
    #[serde(default = "yes")]
    pub discovery: bool,
}

fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct Item {
    uri: String,
    name: String,
    size: u64,
    #[serde(default)]
    modified: u64,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Order {
    SetName { name: String },
    SetVisibility { visibility: Visibility },
    SetClipboard { on: bool },
    SetFollowAudio { on: bool },
    SetPrefs { device: DeviceId, prefs: DevicePrefs },
    SetLook { device: DeviceId, look: Option<String> },
    SetHeadsetLook { address: String, look: Option<String> },
    ShareHeadset { address: String, shared: bool },
    MoveHeadset { address: String, to: DeviceId },
    Pair { device: DeviceId },
    PairAddress { address: String },
    Forget { device: DeviceId },
    Answer {
        prompt: u64,
        accept: bool,
        #[serde(default)]
        mine: bool,
    },
    Send { device: DeviceId, files: Vec<Item> },
    Cancel { transfer: u64 },
    ClearTransfers,
    OpenUrl { device: DeviceId, url: String },
    ShareText { text: String, to: Option<DeviceId> },
    CopyAgain { clip: u64 },
    ClearClips,
    /// El móvil ha cambiado de red o se ha encendido la pantalla.
    NetworkChanged,
    SetAutoUpdate { on: bool },
    /// Por dónde va la actualización, que en Android la baja y la instala la app.
    SetUpdate { stage: UpdateStage, version: Option<String> },
    /// De dónde se baja la lista de versiones; nada si esta copia no se actualiza sola.
    ListUrl,
    /// La versión que anuncia esa lista, si es auténtica y más nueva.
    Newer { list: String },
}

pub struct Engine {
    /// Siempre está; solo se saca al destruir el motor.
    runtime: Option<Runtime>,
    nexo: Nexo,
    phone: Arc<dyn Phone>,
}

impl Engine {
    pub fn start(config: Config, phone: Arc<dyn Phone>) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("nexo")
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let battery = phone.clone();
        let host = Host {
            form: if config.tablet { Form::Tablet } else { Form::Phone },
            model: config.model,
            clipboard: Some(Arc::new(WriteOnly(phone.clone()))),
            audio: Some(Arc::new(Audio(phone.clone()))),
            battery: Some(Arc::new(move || battery.battery())),
            network: None,
        };
        let options = Options {
            data_dir: config.data_dir,
            name: config.name,
            downloads: config.downloads,
            port: 47_821,
            discovery: config.discovery,
        };
        let nexo = runtime.block_on(Nexo::start(options, host)).map_err(|e| e.to_string())?;

        let (mut changes, to) = (nexo.changes(), phone.clone());
        runtime.spawn(async move {
            while changes.changed().await.is_ok() {
                to.changed();
                // Con un envío en marcha el estado cambia sin parar; la pantalla no necesita más.
                tokio::time::sleep(Duration::from_millis(60)).await;
            }
        });
        let (mut events, to) = (nexo.events(), phone.clone());
        runtime.spawn(async move {
            use tokio::sync::broadcast::error::RecvError;
            loop {
                match events.recv().await {
                    Ok(event) => to.event(describe(event)),
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        });
        Ok(Self { runtime: Some(runtime), nexo, phone })
    }

    pub fn snapshot(&self) -> String {
        serde_json::to_string(&self.nexo.snapshot()).expect("estado serializable")
    }

    /// Cumple una orden y espera a que termine. Las que hablan con otro equipo tardan: fuera del hilo de la pantalla.
    pub fn call(&self, order: &str) -> Result<Value, String> {
        let order = serde_json::from_str(order).map_err(|e| format!("orden no válida: {e}"))?;
        let (n, text) = (&self.nexo, |e: nexo_core::Error| e.to_string());
        match order {
            Order::SetName { name } => n.set_name(&name),
            Order::SetVisibility { visibility } => n.set_visibility(visibility),
            Order::SetClipboard { on } => n.set_clipboard(on),
            Order::SetFollowAudio { on } => n.set_follow_audio(on),
            Order::SetPrefs { device, prefs } => n.set_prefs(device, prefs).map_err(text)?,
            Order::SetLook { device, look } => n.set_look(device, look.as_deref()).map_err(text)?,
            Order::SetHeadsetLook { address, look } => n.set_headset_look(&address, look.as_deref()),
            Order::ShareHeadset { address, shared } => n.share_headset(&address, shared),
            Order::MoveHeadset { address, to } => self.wait(n.move_headset(&address, to)).map_err(text)?,
            Order::Pair { device } => self.wait(n.pair(device)).map_err(text)?,
            Order::PairAddress { address } => {
                let address = address.trim().parse().map_err(|_| "escribe la dirección como 192.168.1.20:47821")?;
                self.wait(n.pair_with_address(address)).map_err(text)?;
            }
            Order::Forget { device } => self.wait(n.forget(device)).map_err(text)?,
            Order::Answer { prompt, accept, mine } => n.answer(prompt, accept, mine),
            Order::Send { device, files } => return Ok(json!(self.send(device, files))),
            Order::Cancel { transfer } => n.cancel(transfer),
            Order::ClearTransfers => n.clear_transfers(),
            Order::OpenUrl { device, url } => self.wait(n.open_url(device, &url)).map_err(text)?,
            Order::ShareText { text: copied, to } => {
                return n.share_clip(ClipContent::text(copied), to).map(|n| json!(n)).map_err(text);
            }
            Order::CopyAgain { clip } => n.copy_again(clip),
            Order::ClearClips => n.clear_clips(),
            Order::NetworkChanged => n.network_changed(),
            Order::SetAutoUpdate { on } => n.set_auto_update(on),
            Order::SetUpdate { stage, version } => n.set_update(stage, version),
            Order::ListUrl => return Ok(json!(update::possible().then(update::list_url))),
            Order::Newer { list } => return update::newer(list.as_bytes(), "NexoDrop-Android.apk").map(|r| json!(r)).map_err(text),
        }
        Ok(Value::Null)
    }

    pub fn share_image(&self, png: Vec<u8>, to: Option<DeviceId>) -> Result<usize, String> {
        let (width, height) = png_size(&png).ok_or("no es una imagen PNG")?;
        self.nexo.share_clip(ClipContent::Image { width, height, png }, to).map_err(|e| e.to_string())
    }

    pub fn clip_image(&self, clip: u64) -> Option<Vec<u8>> {
        self.nexo.clip_image(clip)
    }

    /// Cierra las conexiones. Las órdenes que estén esperando a otro equipo terminan con error.
    pub fn stop(&self) {
        self.nexo.shutdown();
    }

    fn wait<T>(&self, work: impl Future<Output = T>) -> T {
        self.runtime.as_ref().expect("existe hasta destruir el motor").block_on(work)
    }

    fn send(&self, to: DeviceId, files: Vec<Item>) -> u64 {
        let lend = |item: Item| {
            let phone = self.phone.clone();
            Shared {
                name: item.name,
                size: item.size,
                modified: item.modified,
                open: Box::new(move || phone.open(&item.uri)),
            }
        };
        self.nexo.send_shared(to, files.into_iter().map(lend).collect())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // Sin esperar: puede haber un hilo dentro de una llamada al teléfono.
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

fn describe(event: Event) -> Value {
    match event {
        Event::Prompt(p) => {
            let mut v = json!({ "type": "prompt", "id": p.id, "device": p.device, "from": p.device_name });
            v["kind"] = json!(match p.kind {
                PromptKind::Pair { .. } => "pair",
                PromptKind::Files { .. } => "files",
            });
            v
        }
        Event::FilesReceived { from, paths } => json!({ "type": "files", "from": from, "paths": paths }),
        Event::ClipReceived { from } => json!({ "type": "clip", "from": from }),
        Event::HeadsetArrived { name } => json!({ "type": "headsetArrived", "name": name }),
        Event::HeadsetLeft { name, to } => json!({ "type": "headsetLeft", "name": name, "to": to }),
        Event::OpenUrl { from, url } => json!({ "type": "url", "from": from, "url": url }),
        Event::Joined { name, by } => json!({ "type": "joined", "name": name, "by": by }),
        Event::Removed { by } => json!({ "type": "removed", "by": by }),
    }
}

/// Los móviles no dejan vigilar el portapapeles, pero sí escribir en él.
struct WriteOnly(Arc<dyn Phone>);

impl Clipboard for WriteOnly {
    fn change_count(&self) -> Option<u64> {
        Some(0)
    }
    fn read(&self) -> ClipRead {
        ClipRead::Empty
    }
    fn write(&self, content: &ClipContent) -> io::Result<()> {
        match content {
            ClipContent::Text { text } => self.0.write_text(text),
            ClipContent::Image { png, .. } => self.0.write_image(png),
        }
    }
}

struct Audio(Arc<dyn Phone>);

impl AudioRouter for Audio {
    fn headsets(&self) -> io::Result<Vec<Headset>> {
        let mut list = self.0.headsets()?;
        list.retain_mut(|h| normalize_address(&h.address).map(|a| h.address = a).is_some());
        Ok(list)
    }
    fn connect(&self, address: &str) -> io::Result<()> {
        self.0.connect(address)
    }
    fn disconnect(&self, address: &str) -> io::Result<()> {
        self.0.disconnect(address)
    }
    fn playing(&self) -> bool {
        self.0.playing()
    }
    fn in_call(&self) -> bool {
        self.0.in_call()
    }
}

fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let head = png.get(..24)?.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let word = |at: usize| u32::from_be_bytes(head[at..at + 4].try_into().unwrap());
    Some((word(8), word(12)))
}

#[cfg(test)]
mod tests;
