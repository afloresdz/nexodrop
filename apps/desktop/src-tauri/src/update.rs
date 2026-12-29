//! La app se actualiza sola: baja la versión nueva, la comprueba y la pone cuando nadie la está usando.
//! Qué versión hay y si es auténtica lo decide `nexo_core::update`.

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use nexo_core::{Nexo, UpdateStage, update};
use tauri::{AppHandle, Manager, async_runtime};
use tauri_plugin_opener::OpenerExt;
use tokio::{sync::Notify, time::Instant};

/// Al arrancar hay cosas más urgentes.
const FIRST: Duration = Duration::from_secs(20);
const EVERY: Duration = Duration::from_secs(6 * 3600);
/// Si no se ha podido mirar. Al encender un portátil, el wifi suele llegar después que la app.
const RETRY: Duration = Duration::from_secs(10 * 60);
const TICK: Duration = Duration::from_secs(5);
/// Tiempo sin usarse antes de cambiarla: justo después de cerrar la ventana puede estar empezando otra cosa.
const QUIET: u32 = 4;

/// Lo que hay que cambiar.
#[derive(Clone)]
struct Place {
    app: PathBuf,
    /// Desde el .dmg o una copia protegida no se puede: solo se avisa.
    fixed: bool,
}

#[derive(Clone)]
struct Ready {
    version: String,
    file: PathBuf,
}

#[derive(Default)]
pub struct Updates {
    place: Option<Place>,
    ready: Mutex<Option<Ready>>,
    asked: Notify,
}

impl Updates {
    fn ready(&self) -> Option<Ready> {
        self.ready.lock().unwrap().clone()
    }

    /// Mirar ahora, sin esperar a que toque.
    pub fn look(&self) {
        self.asked.notify_one();
    }
}

/// Empieza a vigilar, si esta copia está instalada y sabe de quién fiarse.
pub fn start(app: &AppHandle, nexo: &Nexo) {
    let place = system::place().filter(|_| update::possible());
    let updates = Arc::new(Updates { place, ..Default::default() });
    app.manage(updates.clone());
    let Some(place) = updates.place.clone() else { return };
    nexo.set_update(UpdateStage::Idle, None);
    async_runtime::spawn(watch(app.clone(), nexo.clone(), updates, place));
}

async fn watch(app: AppHandle, nexo: Nexo, updates: Arc<Updates>, place: Place) {
    let dir = match app.path().app_cache_dir() {
        Ok(d) => d.join("actualizacion"),
        Err(e) => return tracing::warn!("sin sitio para las actualizaciones: {e}"),
    };
    let (mut next, mut quiet) = (Instant::now() + FIRST, 0);
    loop {
        let waiting = updates.ready().is_some();
        let asked = tokio::select! {
            _ = tokio::time::sleep_until(if waiting { next.min(Instant::now() + TICK) } else { next }) => false,
            _ = updates.asked.notified() => true,
        };
        let auto = nexo.snapshot().me.update.is_some_and(|u| u.auto);
        if asked || Instant::now() >= next {
            let done = !(asked || auto) || look(&nexo, &updates, &place, &dir).await;
            next = Instant::now() + if done { EVERY } else { RETRY };
        }
        let idle = app.webview_windows().is_empty() && !nexo.busy();
        quiet = if auto && idle && updates.ready().is_some() { quiet + 1 } else { 0 };
        if quiet > QUIET {
            quiet = 0;
            install(&app, &nexo, &updates, false).await;
        }
    }
}

/// Devuelve `false` si no se ha podido.
async fn look(nexo: &Nexo, updates: &Updates, place: &Place, dir: &Path) -> bool {
    let before = updates.ready().map(|r| r.version);
    if before.is_none() {
        nexo.set_update(UpdateStage::Busy, None);
    }
    let (dir, fixed) = (dir.to_owned(), place.fixed);
    let found = async_runtime::spawn_blocking(move || fetch(&dir, fixed)).await;
    match found.map_err(|e| e.to_string()).and_then(|r| r) {
        Ok(Found::Nothing) => {
            *updates.ready.lock().unwrap() = None;
            nexo.set_update(UpdateStage::Latest, None);
        }
        Ok(Found::ByHand(version)) => nexo.set_update(UpdateStage::Manual, Some(version)),
        Ok(Found::Ready(new)) => {
            nexo.set_update(UpdateStage::Ready, Some(new.version.clone()));
            *updates.ready.lock().unwrap() = Some(new);
        }
        Err(e) => {
            // Sin internet, por ejemplo. Lo que ya estuviera listo sigue sirviendo.
            tracing::info!("actualizaciones: {e}");
            let stage = if before.is_some() { UpdateStage::Ready } else { UpdateStage::Idle };
            nexo.set_update(stage, before);
            return false;
        }
    }
    true
}

enum Found {
    Nothing,
    ByHand(String),
    Ready(Ready),
}

fn fetch(dir: &Path, fixed: bool) -> Result<Found, String> {
    #[allow(deprecated)] // El que ya usa el motor. Aquí no hay secretos que guardar para dentro de veinte años.
    let get = |url: &str, limit: Duration| {
        let tls = ureq::tls::TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .build();
        let config = ureq::Agent::config_builder()
            .https_only(url.starts_with("https:")) // tampoco al redirigir
            .tls_config(tls)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(limit));
        config.build().new_agent().get(url).call()
    };
    let list = match get(&update::list_url(), Duration::from_secs(60)) {
        Ok(mut r) => r.body_mut().with_config().limit(update::LIST_MAX).read_to_vec().map_err(|e| e.to_string())?,
        // Una versión recién creada tarda unos minutos en tener sus archivos.
        Err(ureq::Error::StatusCode(404)) => return Ok(Found::Nothing),
        Err(e) => return Err(e.to_string()),
    };
    let Some(new) = update::newer(&list, system::FILE).map_err(|e| e.to_string())? else {
        let _ = fs::remove_dir_all(dir);
        return Ok(Found::Nothing);
    };
    if fixed {
        return Ok(Found::ByHand(new.version));
    }
    let dir = dir.join(&new.version);
    let file = dir.join(system::FILE);
    if !new.saved(&file) {
        // Solo se guarda la última.
        if let Some(all) = dir.parent() {
            let _ = fs::remove_dir_all(all);
        }
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let body = get(&new.url, Duration::from_secs(30 * 60)).map_err(|e| e.to_string())?.into_body();
        new.save(body.into_reader(), &file).map_err(|e| e.to_string())?;
    }
    system::prepare(&dir, &file).map_err(|e| format!("no se ha podido preparar la {}: {e}", new.version))?;
    Ok(Found::Ready(Ready { version: new.version, file }))
}

/// Pone la versión nueva y vuelve a abrir la app: a la vista si lo ha pedido la persona, y si no, sin que se note.
async fn install(app: &AppHandle, nexo: &Nexo, updates: &Updates, show: bool) {
    let (Some(ready), Some(place)) = (updates.ready(), updates.place.clone()) else { return };
    let version = ready.version.clone();
    match async_runtime::spawn_blocking(move || system::swap(&place.app, &ready.file, show)).await {
        Ok(Ok(())) => {
            tracing::info!("actualizada a la {version}");
            app.exit(0);
        }
        failed => {
            tracing::warn!("no se ha podido instalar la {version}: {failed:?}");
            *updates.ready.lock().unwrap() = None;
            nexo.set_update(UpdateStage::Manual, Some(version));
        }
    }
}

/// Botón «Actualizar» de Ajustes: instala la que esté lista o, si aquí no se puede, lleva a la descarga.
pub async fn go(app: &AppHandle, nexo: &Nexo, updates: &Updates) -> Result<(), String> {
    if updates.ready().is_none() {
        return app.opener().open_url(update::page(), None::<&str>).map_err(|e| e.to_string());
    }
    if nexo.busy() {
        return Err("Hay un envío en marcha. Se actualizará al terminar.".into());
    }
    install(app, nexo, updates, true).await;
    Ok(())
}

#[cfg(target_os = "macos")]
mod system {
    use std::{ffi::CString, os::unix::ffi::OsStrExt, process::Command};

    use super::*;

    pub const FILE: &str = "NexoDrop-Mac.dmg";
    const APP: &str = "NexoDrop.app";

    pub fn place() -> Option<Place> {
        let exe = std::env::current_exe().ok()?;
        let app = exe.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"))?.to_owned();
        let fixed = app.starts_with("/Volumes") || app.components().any(|c| c.as_os_str() == "AppTranslocation");
        Some(Place { app, fixed })
    }

    /// Saca la app del .dmg y la deja al lado, para que cambiarla sea un instante.
    pub fn prepare(dir: &Path, dmg: &Path) -> io::Result<()> {
        let (disk, app) = (dir.join("disco"), dir.join(APP));
        if app.exists() {
            fs::remove_dir_all(&app)?;
        }
        fs::create_dir_all(&disk)?;
        run(Command::new("hdiutil").args(["attach", "-readonly", "-nobrowse", "-noautoopen", "-quiet", "-mountpoint"]).args([&disk, dmg]))?;
        let copied = run(Command::new("ditto").args([&disk.join(APP), &app]));
        if run(Command::new("hdiutil").args(["detach", "-quiet"]).arg(&disk)).is_err() {
            run(Command::new("hdiutil").args(["detach", "-force", "-quiet"]).arg(&disk))?;
        }
        copied?;
        run(Command::new("codesign").args(["--verify", "--deep", "--strict"]).arg(&app))
    }

    pub fn swap(app: &Path, dmg: &Path, show: bool) -> io::Result<()> {
        let new = dmg.with_file_name(APP);
        exchange(&new, app)?;
        // Para que el Finder y el Dock vean el icono y la versión nuevos.
        let _ = run(Command::new("touch").arg(app));
        // Espera a que esta termine y abre la nueva como lo haría el Finder.
        let script = r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; app=$2; shift 2; exec open "$app" "$@""#;
        let mut open = Command::new("/bin/sh");
        open.args(["-c", script, "sh", &std::process::id().to_string()]).arg(app);
        if !show {
            open.args(["--args", "--oculto"]);
        }
        open.spawn().map(drop)
    }

    fn run(command: &mut Command) -> io::Result<()> {
        let out = command.output()?;
        if out.status.success() {
            return Ok(());
        }
        Err(io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_owned()))
    }

    /// Las dos cambian de sitio a la vez: en ningún momento falta la app.
    fn exchange(a: &Path, b: &Path) -> io::Result<()> {
        let (a, b) = (CString::new(a.as_os_str().as_bytes())?, CString::new(b.as_os_str().as_bytes())?);
        // SAFETY: son dos rutas terminadas en cero que viven durante la llamada.
        match unsafe { libc::renamex_np(a.as_ptr(), b.as_ptr(), libc::RENAME_SWAP) } {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

#[cfg(windows)]
mod system {
    use std::process::Command;

    use super::*;

    pub const FILE: &str = "NexoDrop-Windows.exe";

    pub fn place() -> Option<Place> {
        let app = std::env::current_exe().ok()?;
        // Sin desinstalador al lado, no la puso el instalador.
        app.with_file_name("uninstall.exe").exists().then_some(Place { app, fixed: false })
    }

    pub fn prepare(_: &Path, _: &Path) -> io::Result<()> {
        Ok(())
    }

    /// El instalador, en silencio, espera a que esta se cierre y abre la nueva.
    pub fn swap(_: &Path, installer: &Path, show: bool) -> io::Result<()> {
        let mut run = Command::new(installer);
        run.args(["/S", "/UPDATE", "/R"]);
        if !show {
            run.args(["/ARGS", "--oculto"]);
        }
        run.spawn().map(drop)
    }
}

/// En Linux aún no se reparte ningún instalador.
#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use super::*;

    pub const FILE: &str = "";

    pub fn place() -> Option<Place> {
        None
    }

    pub fn prepare(_: &Path, _: &Path) -> io::Result<()> {
        Ok(())
    }

    pub fn swap(_: &Path, _: &Path, _: bool) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}
