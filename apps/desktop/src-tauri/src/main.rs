#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Envoltorio de escritorio: bandeja, ventana, notificaciones y puente con la interfaz.
//! El motor vive en este proceso; la ventana se destruye al cerrarla para no gastar
//! memoria mientras NexoDrop trabaja en segundo plano.

mod share;
mod update;

use std::{net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};

use nexo_core::{DeviceId, DevicePrefs, Event, Nexo, Options, PromptKind, Snapshot, Visibility};
use tauri::{
    AppHandle, Emitter, Manager, RunEvent, State, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry,
    image::Image,
    ipc::Response,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    window::Color,
};
use tauri_plugin_dialog::{DialogExt, FilePath};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;
use update::Updates;

type Res<T = ()> = Result<T, String>;

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// ---- Órdenes de la interfaz -----------------------------------------------------

#[tauri::command]
fn snapshot(nexo: State<'_, Nexo>) -> Snapshot {
    nexo.snapshot()
}

#[tauri::command]
async fn send(nexo: State<'_, Nexo>, device: DeviceId, files: Vec<PathBuf>) -> Res {
    nexo.send(device, files);
    Ok(())
}

#[tauri::command]
async fn pick_and_send(app: AppHandle, nexo: State<'_, Nexo>, device: DeviceId, folder: bool) -> Res {
    let (tx, rx) = tokio::sync::oneshot::channel::<Option<Vec<FilePath>>>();
    let dialog = app.dialog().file();
    let done = move |picked| drop(tx.send(picked));
    if folder { dialog.pick_folders(done) } else { dialog.pick_files(done) }
    let picked = rx.await.ok().flatten().unwrap_or_default();
    let paths: Vec<PathBuf> = picked.into_iter().filter_map(|p| p.into_path().ok()).collect();
    if !paths.is_empty() {
        nexo.send(device, paths);
    }
    Ok(())
}

#[tauri::command]
async fn pick_downloads(app: AppHandle, nexo: State<'_, Nexo>) -> Res {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |p| drop(tx.send(p)));
    match rx.await.ok().flatten().and_then(|p| p.into_path().ok()) {
        Some(dir) => nexo.set_downloads(dir).map_err(text),
        None => Ok(()),
    }
}

#[tauri::command]
fn cancel(nexo: State<'_, Nexo>, transfer: u64) {
    nexo.cancel(transfer);
}

/// La interfaz pide por identificador, nunca por ruta: solo se muestra lo recibido.
#[tauri::command]
async fn reveal(app: AppHandle, nexo: State<'_, Nexo>, transfer: u64) -> Res {
    let t = nexo.snapshot().transfers.into_iter().find(|t| t.id == transfer && !t.outgoing);
    let path = t.and_then(|t| t.paths.into_iter().next()).ok_or("no se encuentra el archivo")?;
    app.opener().reveal_item_in_dir(path).map_err(text)
}

#[tauri::command]
fn clear_transfers(nexo: State<'_, Nexo>) {
    nexo.clear_transfers();
}

#[tauri::command]
fn answer(nexo: State<'_, Nexo>, prompt: u64, accept: bool, mine: bool) {
    nexo.answer(prompt, accept, mine);
}

#[tauri::command]
async fn pair(nexo: State<'_, Nexo>, device: DeviceId) -> Res {
    nexo.pair(device).await.map_err(text)
}

#[tauri::command]
async fn pair_address(nexo: State<'_, Nexo>, address: String) -> Res {
    let addr: SocketAddr = address.parse().map_err(|_| "escribe la dirección como 192.168.1.20:47821")?;
    nexo.pair_with_address(addr).await.map(drop).map_err(text)
}

#[tauri::command]
async fn forget(nexo: State<'_, Nexo>, device: DeviceId) -> Res {
    nexo.forget(device).await.map_err(text)
}

#[tauri::command]
fn set_name(nexo: State<'_, Nexo>, name: String) {
    nexo.set_name(&name);
}

#[tauri::command]
async fn set_visibility(nexo: State<'_, Nexo>, visibility: Visibility) -> Res {
    nexo.set_visibility(visibility);
    Ok(())
}

#[tauri::command]
fn set_clipboard(nexo: State<'_, Nexo>, on: bool) {
    nexo.set_clipboard(on);
}

#[tauri::command]
fn set_follow_audio(nexo: State<'_, Nexo>, on: bool) {
    nexo.set_follow_audio(on);
}

#[tauri::command]
fn set_auto_update(nexo: State<'_, Nexo>, on: bool) {
    nexo.set_auto_update(on);
}

#[tauri::command]
fn look_for_update(updates: State<'_, Arc<Updates>>) {
    updates.look();
}

#[tauri::command]
async fn update_now(app: AppHandle, nexo: State<'_, Nexo>, updates: State<'_, Arc<Updates>>) -> Res {
    update::go(&app, &nexo, &updates).await
}

#[tauri::command]
fn set_prefs(nexo: State<'_, Nexo>, device: DeviceId, prefs: DevicePrefs) -> Res {
    nexo.set_prefs(device, prefs).map_err(text)
}

#[tauri::command]
fn set_look(nexo: State<'_, Nexo>, device: DeviceId, look: Option<String>) -> Res {
    nexo.set_look(device, look.as_deref()).map_err(text)
}

#[tauri::command]
fn set_headset_look(nexo: State<'_, Nexo>, address: String, look: Option<String>) {
    nexo.set_headset_look(&address, look.as_deref());
}

#[tauri::command]
fn share_headset(nexo: State<'_, Nexo>, address: String, shared: bool) {
    nexo.share_headset(&address, shared);
}

#[tauri::command]
async fn move_headset(nexo: State<'_, Nexo>, address: String, to: DeviceId) -> Res {
    nexo.move_headset(&address, to).await.map_err(text)
}

#[tauri::command]
async fn copy_again(nexo: State<'_, Nexo>, clip: u64) -> Res {
    nexo.copy_again(clip);
    Ok(())
}

#[tauri::command]
fn clear_clips(nexo: State<'_, Nexo>) {
    nexo.clear_clips();
}

#[tauri::command]
fn clip_image(nexo: State<'_, Nexo>, clip: u64) -> Response {
    Response::new(nexo.clip_image(clip).unwrap_or_default())
}

#[tauri::command]
async fn open_url(nexo: State<'_, Nexo>, device: DeviceId, url: String) -> Res {
    nexo.open_url(device, &url).await.map_err(text)
}

#[tauri::command]
fn addresses(nexo: State<'_, Nexo>) -> Vec<String> {
    let port = nexo.port();
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    let v4 = all.into_iter().filter(|i| !i.is_loopback() && !i.is_link_local()).filter_map(|i| match i.ip() {
        std::net::IpAddr::V4(ip) => Some(format!("{ip}:{port}")),
        _ => None,
    });
    v4.take(3).collect()
}

// ---- Ventana, bandeja y sucesos ---------------------------------------------------

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
        .title("NexoDrop")
        .inner_size(1080.0, 720.0)
        .min_inner_size(380.0, 560.0);
    dress(window, 28.0);
}

/// Abre una ventana con el aspecto de NexoDrop. `buttons` es la altura de los botones de ventana del Mac.
fn dress(window: WebviewWindowBuilder<Wry, AppHandle>, buttons: f64) {
    // En el Mac la interfaz llega hasta arriba y los botones de ventana flotan encima.
    #[cfg(target_os = "macos")]
    let window = window
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(tauri::LogicalPosition::new(19.0, buttons));
    #[cfg(not(target_os = "macos"))]
    let _ = buttons;
    match window.build() {
        Ok(w) => {
            paint(&w);
            let same = w.clone();
            w.on_window_event(move |e| {
                if let WindowEvent::ThemeChanged(_) = e {
                    paint(&same);
                }
            });
        }
        Err(e) => tracing::error!("no se pudo abrir la ventana: {e}"),
    }
}

/// Da a la ventana el color de fondo de la interfaz: ni destello blanco al abrir en modo
/// oscuro ni, en Windows 11, una barra de título de otro color.
fn paint(w: &WebviewWindow) {
    let dark = w.theme().is_ok_and(|t| t == Theme::Dark);
    let (r, g, b) = if dark { (0x10, 0x10, 0x13) } else { (0xee, 0xee, 0xf1) };
    let _ = w.set_background_color(Some(Color(r, g, b, 255)));
    #[cfg(windows)]
    if let Ok(hwnd) = w.hwnd() {
        use windows::Win32::{Foundation::HWND, Graphics::Dwm::{DWMWA_CAPTION_COLOR, DwmSetWindowAttribute}};
        let color = u32::from_le_bytes([r, g, b, 0]);
        // SAFETY: la ventana está viva y el atributo es un COLORREF de cuatro bytes.
        // En Windows 10 no existe y la llamada falla sin consecuencias.
        let _ = unsafe { DwmSetWindowAttribute(HWND(hwnd.0), DWMWA_CAPTION_COLOR, (&raw const color).cast(), 4) };
    }
}

/// La N en una sola tinta. La barra de menús del Mac la tiñe ella misma; en los demás, blanca
/// salvo que la barra de tareas sea clara.
fn tray_icon() -> tauri::Result<Image<'static>> {
    if cfg!(target_os = "macos") {
        return Image::from_bytes(include_bytes!("../icons/tray.png"));
    }
    let icon = Image::from_bytes(include_bytes!("../icons/tray-windows.png"))?;
    #[cfg(windows)]
    if taskbar::light() {
        return Ok(icon);
    }
    let white = icon.rgba().chunks_exact(4).flat_map(|p| [255, 255, 255, p[3]]).collect();
    Ok(Image::new_owned(white, icon.width(), icon.height()))
}

/// La barra de tareas de Windows tiene su propio modo claro u oscuro, distinto del de las apps.
#[cfg(windows)]
mod taskbar {
    use windows::{
        Win32::System::Registry::{
            HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, REG_NOTIFY_CHANGE_LAST_SET, RRF_RT_REG_DWORD, RegGetValueW,
            RegNotifyChangeKeyValue, RegOpenKeyExW,
        },
        core::{PCWSTR, w},
    };

    const KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");

    pub fn light() -> bool {
        let (mut on, mut size) = (0u32, 4u32);
        // SAFETY: se pide un DWORD y se da sitio para uno.
        let res = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, KEY, w!("SystemUsesLightTheme"), RRF_RT_REG_DWORD, None, Some((&raw mut on).cast()), Some(&mut size))
        };
        res.is_ok() && on == 1
    }

    /// Espera a que cambie, sin gastar nada mientras tanto. No vuelve.
    pub fn watch(changed: impl Fn()) {
        let mut key = HKEY::default();
        // SAFETY: la clave se abre una vez y queda abierta mientras viva el hilo.
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, KEY, None, KEY_NOTIFY, &mut key) }.is_err() {
            return;
        }
        while unsafe { RegNotifyChangeKeyValue(key, false, REG_NOTIFY_CHANGE_LAST_SET, None, false) }.is_ok() {
            changed();
        }
    }
}

fn tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Abrir NexoDrop", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Salir", true, None::<&str>)?;
    #[cfg(windows)]
    {
        let app = app.clone();
        std::thread::spawn(move || {
            taskbar::watch(|| {
                if let (Some(tray), Ok(icon)) = (app.tray_by_id("nexo"), tray_icon()) {
                    let _ = tray.set_icon(Some(icon));
                }
            });
        });
    }
    TrayIconBuilder::with_id("nexo")
        .icon(tray_icon()?)
        .icon_as_template(cfg!(target_os = "macos"))
        .tooltip("NexoDrop")
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id.as_ref() {
            "quit" => app.exit(0),
            _ => show(app),
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    if let Err(e) = app.notification().builder().title(title).body(body).show() {
        tracing::debug!("notificación: {e}");
    }
}

/// Lleva el estado a las ventanas, como mucho veinte veces por segundo.
async fn feed_windows(app: AppHandle, nexo: Nexo) {
    let mut changes = nexo.changes();
    while changes.changed().await.is_ok() {
        for window in ["main", share::WINDOW] {
            if app.get_webview_window(window).is_some() {
                let _ = app.emit_to(window, "state", nexo.snapshot());
            }
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn feed_system(app: AppHandle, nexo: Nexo) {
    use tokio::sync::broadcast::error::RecvError;
    let mut events = nexo.events();
    loop {
        let event = match events.recv().await {
            Ok(e) => e,
            Err(RecvError::Lagged(_)) => continue,
            Err(RecvError::Closed) => return,
        };
        let focused = app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false));
        match event {
            Event::Prompt(p) => {
                if !focused {
                    let body = match p.kind {
                        PromptKind::Pair { .. } => "Quiere emparejarse con este equipo".into(),
                        PromptKind::Files { title, files: 1, .. } => format!("Quiere enviarte {title}"),
                        PromptKind::Files { files, .. } => format!("Quiere enviarte {files} archivos"),
                    };
                    notify(&app, &p.device_name, &body);
                }
                show(&app);
            }
            Event::FilesReceived { from, paths } if !focused => {
                let name = paths.first().and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy();
                let more = if paths.len() > 1 { format!(" y {} más", paths.len() - 1) } else { String::new() };
                notify(&app, &format!("Recibido de {from}"), &format!("{name}{more}"));
            }
            Event::OpenUrl { url, .. } => {
                // El motor ya garantiza que es http(s) y que viene de un equipo emparejado.
                if let Err(e) = app.opener().open_url(url, None::<&str>) {
                    tracing::warn!("no se pudo abrir el enlace: {e}");
                }
            }
            Event::Joined { name, by } => {
                notify(&app, &format!("{name}, entre tus equipos"), &format!("Lo has emparejado desde {by}"));
            }
            Event::Removed { by } => {
                notify(&app, "Este equipo ya no está entre los tuyos", &format!("Lo han quitado desde {by}"));
            }
            Event::HeadsetLeft { name, to } if !focused => notify(&app, &name, &format!("Ahora en {to}")),
            _ => {}
        }
    }
}

fn main() {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).init();
    #[cfg(windows)]
    if share::menu::errand() {
        return;
    }
    // Permite probar dos instancias en una máquina con datos separados.
    let test_dir = std::env::var_os("NEXO_DATOS").map(PathBuf::from);

    let testing = test_dir.is_some();
    let mut builder = tauri::Builder::default();
    if !testing {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            // Crear una ventana mientras Windows espera la respuesta de este aviso la dejaría colgada.
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                match share::from_args(&app, &args, cwd.as_ref()) {
                    Some(content) => share::open(&app, content),
                    None => show(&app),
                }
            });
        }));
    }
    let app = builder
        .manage(share::Sharing::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            snapshot, send, pick_and_send, pick_downloads, cancel, reveal, clear_transfers, answer, pair,
            pair_address, forget, set_name, set_visibility, set_clipboard, set_follow_audio, set_prefs,
            set_look, set_headset_look, share_headset, move_headset, copy_again, clear_clips, clip_image, open_url, addresses,
            set_auto_update, look_for_update, update_now, share::shared, share::share_to, share::close_share, share::share_menu,
            share::set_share_menu
        ])
        .setup(move |app| {
            let paths = app.path();
            let downloads = match &test_dir {
                Some(d) => d.join("recibidos"),
                None => paths.download_dir().or_else(|_| paths.home_dir())?,
            };
            std::fs::create_dir_all(&downloads)?;
            let options = Options {
                data_dir: test_dir.unwrap_or(paths.app_data_dir()?),
                name: std::env::var("NEXO_NOMBRE").unwrap_or_else(|_| nexo_platform::device_name()),
                downloads,
                port: 47821,
                discovery: true,
            };
            let nexo = tauri::async_runtime::block_on(Nexo::start(options, nexo_platform::host(true)))?;
            app.manage(nexo.clone());
            #[cfg(target_os = "macos")]
            if !testing {
                share::menu::first_time(paths.app_data_dir()?);
            }
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(feed_windows(handle.clone(), nexo.clone()));
            tauri::async_runtime::spawn(feed_system(handle.clone(), nexo.clone()));
            update::start(&handle, &nexo);
            if let Err(e) = tray(&handle) {
                tracing::warn!("sin icono en la bandeja: {e}");
            }
            let args: Vec<String> = std::env::args().collect();
            // Al arrancar con el sistema basta con la bandeja.
            match share::from_args(&handle, &args, &std::env::current_dir().unwrap_or_default()) {
                Some(content) => share::open(&handle, content),
                None if cfg!(target_os = "macos") || args.iter().any(|a| a == "--oculto") => {}
                None => show(&handle),
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar NexoDrop");

    // En el Mac hay que esperar a saber si se ha abierto para compartir algo.
    #[cfg(target_os = "macos")]
    let mut starting = !std::env::args().any(|a| a == "--oculto");
    app.run(move |app, event| match event {
        // Cerrar la ventana no cierra NexoDrop: solo «Salir», que lleva código.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => app.state::<Nexo>().shutdown(),
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            let files: Vec<PathBuf> = urls.iter().filter_map(|u| u.to_file_path().ok()).collect();
            if !files.is_empty() {
                share::open(app, share::Content::Files(files));
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => match nexo_platform::shared_text() {
            Some(words) => share::open(app, share::Content::Text(words)),
            None => show(app),
        },
        #[cfg(target_os = "macos")]
        RunEvent::MainEventsCleared if starting => {
            starting = false;
            match nexo_platform::shared_text() {
                Some(words) => share::open(app, share::Content::Text(words)),
                None if share::resume(app) => {}
                None => show(app),
            }
        }
        _ => {}
    });
}
