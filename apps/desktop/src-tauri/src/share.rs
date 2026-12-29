//! Lo que otras apps comparten con NexoDrop desde el sistema, y la ventana que pregunta a quién enviarlo.
//!
//! - **Mac**: el menú Compartir es la extensión de `compartir/mac`. Los archivos llegan como si se abrieran con NexoDrop y los textos y
//!   enlaces, por un portapapeles propio.
//! - **Windows**: para salir en el menú hace falta el paquete de `compartir/windows`. Windows arranca entonces otro proceso, que recoge lo
//!   compartido, lo deja en el buzón y avisa a la app. «Enviar a» y soltar algo sobre el icono llegan como rutas en la orden.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use nexo_core::{ClipContent, DeviceId, Nexo, is_web_url};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::{Res, dress, text};

pub const WINDOW: &str = "share";
/// El proceso que abre el menú Compartir de Windows ha dejado algo en el buzón.
const INBOX: &str = "--compartido";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Content {
    Files(Vec<PathBuf>),
    Text(String),
}

/// Lo que hay en la ventana, y su número: si llega otra cosa mientras está abierta, la sustituye.
#[derive(Default)]
pub struct Sharing(Mutex<(u64, Option<Content>)>);

/// Lo que necesita la interfaz. Las rutas no salen de aquí.
#[derive(Clone, Serialize)]
pub struct View {
    id: u64,
    title: String,
    files: usize,
    /// Falta si hay alguna carpeta: contarla entera tardaría.
    size: Option<u64>,
    text: Option<String>,
}

fn view(id: u64, content: &Content) -> View {
    match content {
        Content::Files(paths) => {
            let sizes = paths.iter().map(|p| fs::metadata(p).ok().filter(|m| m.is_file()).map(|m| m.len()));
            let title = paths.first().and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy().into_owned();
            View { id, title, files: paths.len(), size: sizes.sum(), text: None }
        }
        // Es una muestra: el texto entero no cabe en la ventana.
        Content::Text(t) => View { id, title: String::new(), files: 0, size: None, text: Some(t.chars().take(400).collect()) },
    }
}

/// Pregunta a quién enviarlo.
pub fn open(app: &AppHandle, content: Content) {
    let new = {
        let sharing = app.state::<Sharing>();
        let mut now = sharing.0.lock().unwrap();
        now.0 += 1;
        now.1 = Some(content);
        view(now.0, now.1.as_ref().unwrap())
    };
    // El Mac entrega los archivos antes de que la app haya arrancado del todo: esperan a `resume`.
    if app.try_state::<Nexo>().is_some() {
        show(app, new);
    }
}

/// Sigue con lo que ha llegado mientras la app arrancaba. Devuelve si había algo.
#[cfg(target_os = "macos")]
pub fn resume(app: &AppHandle) -> bool {
    let waiting = shared(app.state());
    waiting.map(|new| show(app, new)).is_some()
}

fn show(app: &AppHandle, new: View) {
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = app.emit_to(WINDOW, "shared", new);
        let _ = w.set_focus();
        return;
    }
    let window = WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::App("index.html#compartir".into()))
        .title("Compartir con NexoDrop")
        .inner_size(600.0, if cfg!(target_os = "macos") { 384.0 } else { 356.0 })
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        // Sale encima de la app desde la que se comparte.
        .always_on_top(true)
        // Si el Mac deja activa la otra app, que el primer clic ya elija equipo.
        .accept_first_mouse(true)
        .center();
    dress(window, 14.0);
    #[cfg(target_os = "macos")]
    if let Some(w) = app.get_webview_window(WINDOW) {
        let _ = w.set_focus();
    }
}

/// Lo compartido con lo que se ha arrancado, o lo que ha traído otro arranque.
pub fn from_args(app: &AppHandle, args: &[String], cwd: &Path) -> Option<Content> {
    if args.iter().any(|a| a == INBOX) {
        return inbox(app);
    }
    let files: Vec<PathBuf> = args.iter().skip(1).filter(|a| !a.starts_with('-')).map(|a| cwd.join(a)).filter(|p| p.exists()).collect();
    (!files.is_empty()).then_some(Content::Files(files))
}

/// Vacía el buzón. Si se han juntado varios, vale el último.
fn inbox(app: &AppHandle) -> Option<Content> {
    let dir = app.path().app_cache_dir().ok()?.join("compartir");
    let mut notes: Vec<PathBuf> = fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    notes.sort();
    let all: Vec<Content> = notes.iter().filter_map(|n| {
        let read = fs::read(n);
        let _ = fs::remove_file(n);
        serde_json::from_slice(&read.ok()?).ok()
    }).collect();
    all.into_iter().next_back()
}

#[tauri::command]
pub fn shared(sharing: State<'_, Sharing>) -> Option<View> {
    let now = sharing.0.lock().unwrap();
    now.1.as_ref().map(|c| view(now.0, c))
}

/// Devuelve el envío, si son archivos. `open` abre el enlace allí en lugar de copiarlo.
#[tauri::command]
pub async fn share_to(nexo: State<'_, Nexo>, sharing: State<'_, Sharing>, device: DeviceId, open: bool) -> Res<Option<u64>> {
    let content = sharing.0.lock().unwrap().1.clone().ok_or("ya no hay nada que compartir")?;
    match content {
        Content::Files(paths) => return Ok(Some(nexo.send(device, paths))),
        Content::Text(url) if open && is_web_url(&url) => nexo.open_url(device, &url).await.map_err(text)?,
        Content::Text(words) => {
            if nexo.share_clip(ClipContent::Text { text: words }, Some(device)).map_err(text)? == 0 {
                return Err("ese equipo no está conectado".into());
            }
        }
    }
    Ok(None)
}

/// Lo que ya está en camino sigue sin la ventana.
#[tauri::command]
pub async fn close_share(app: AppHandle, sharing: State<'_, Sharing>, main: bool) -> Res {
    sharing.0.lock().unwrap().1 = None;
    if let Some(w) = app.get_webview_window(WINDOW) {
        w.close().map_err(text)?;
    }
    if main {
        crate::show(&app);
    }
    Ok(())
}

/// Si NexoDrop está en el menú Compartir del sistema. Sin respuesta, esta copia no puede estar.
#[tauri::command]
pub async fn share_menu() -> Option<bool> {
    tauri::async_runtime::spawn_blocking(menu::on).await.ok().flatten()
}

#[tauri::command]
pub async fn set_share_menu(on: bool) -> Res {
    tauri::async_runtime::spawn_blocking(move || menu::set(on)).await.map_err(text)?
}

#[cfg(target_os = "macos")]
pub mod menu {
    use std::{process::Command, thread, time::Duration};

    use super::*;

    const ID: &str = "app.nexo.desktop.compartir";

    fn pluginkit(args: &[&str]) -> Res<String> {
        let out = Command::new("/usr/bin/pluginkit").args(args).output().map_err(text)?;
        if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) } else { Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()) }
    }

    /// Cada línea empieza por «+» si está encendida.
    pub fn on() -> Option<bool> {
        pluginkit(&["-m", "-i", ID]).ok()?.lines().find(|l| l.contains(ID)).map(|l| l.trim_start().starts_with('+'))
    }

    pub fn set(on: bool) -> Res {
        pluginkit(&["-e", if on { "use" } else { "ignore" }, "-i", ID])?;
        // El sistema tarda un momento en contarlo.
        for _ in 0..20 {
            if self::on() == Some(on) {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(150));
        }
        Err("macOS no ha hecho el cambio. Pruébalo en Ajustes del Sistema, en Extensiones".into())
    }

    /// macOS la trae apagada. Se enciende una vez y nada más: si la persona la apaga, así se queda.
    pub fn first_time(data: PathBuf) {
        let done = data.join("en-el-menu-compartir");
        let extension = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.parent()?.join("PlugIns/Compartir.appex"))).filter(|e| e.exists());
        let Some(extension) = extension.filter(|_| !done.exists()) else { return };
        thread::spawn(move || {
            for _ in 0..10 {
                // Tras una actualización, macOS puede no haberse enterado aún de que la app la trae.
                if on().is_none() {
                    let _ = pluginkit(&["-a", &extension.to_string_lossy()]);
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
                match set(true) {
                    Ok(()) => drop(fs::write(&done, "")),
                    Err(e) => tracing::warn!("no se puede salir en el menú Compartir: {e}"),
                }
                return;
            }
        });
    }
}

#[cfg(windows)]
#[path = "share_windows.rs"]
pub mod menu;

#[cfg(not(any(target_os = "macos", windows)))]
pub mod menu {
    use super::*;

    pub fn on() -> Option<bool> {
        None
    }

    pub fn set(_: bool) -> Res {
        Err("en este sistema no se puede".into())
    }
}
