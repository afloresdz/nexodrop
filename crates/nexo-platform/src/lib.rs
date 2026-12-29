//! Une el motor con las APIs reales de cada sistema.
//!
//! | | Portapapeles | Confidenciales | Cascos |
//! |---|---|---|---|
//! | macOS | NSPasteboard | sí | IOBluetooth + CoreAudio |
//! | Windows | Win32 | sí | Core Audio + KS (`KSPROPSETID_BtAudio`) |
//! | Linux | X11 / Wayland | no | — |
//!
//! En iOS y Android esta capa la escriben los clientes nativos (Swift y Kotlin).

use std::sync::Arc;

use nexo_core::{AudioRouter, Clipboard, Form, Host};

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod clipboard;
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod model;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "macos")]
pub use macos::shared_text;

/// Construye el [`Host`] de este equipo.
///
/// En macOS IOBluetooth solo funciona desde el hilo principal, así que `audio` exige
/// un bucle de eventos en marcha (la app lo tiene; una herramienta de consola, no).
pub fn host(audio: bool) -> Host {
    let battery = battery();
    let Model { name: model, desktop } = model();
    // Una batería puede ser la de un SAI: si el fabricante dice que es de sobremesa, lo es.
    let laptop = battery.is_some() && !desktop;
    Host {
        form: if laptop { Form::Laptop } else { Form::Desktop },
        model,
        clipboard: clipboard(),
        audio: if audio { audio_router() } else { None },
        battery: battery.map(|_| Arc::new(self::battery) as _),
        network: None,
    }
}

/// Lo que el fabricante cuenta del equipo.
#[derive(Default)]
struct Model {
    name: String,
    /// El fabricante lo declara de sobremesa. Muchos dejan el dato sin rellenar.
    desktop: bool,
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn model() -> Model {
    let model = model::read();
    tracing::info!("modelo: {:?}", model.name);
    model
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn model() -> Model {
    Model::default()
}

/// Nombre del equipo tal y como lo ha puesto la persona.
pub fn device_name() -> String {
    let name = whoami::devicename();
    if name.trim().is_empty() { "Mi equipo".into() } else { name }
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn clipboard() -> Option<Arc<dyn Clipboard>> {
    match clipboard::SystemClipboard::new() {
        Ok(c) => Some(Arc::new(c)),
        Err(e) => {
            tracing::warn!("sin portapapeles: {e}");
            None
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn clipboard() -> Option<Arc<dyn Clipboard>> {
    None
}

fn audio_router() -> Option<Arc<dyn AudioRouter>> {
    #[cfg(target_os = "macos")]
    return Some(Arc::new(macos::Router));
    #[cfg(windows)]
    return Some(Arc::new(windows::Router));
    #[cfg(not(any(target_os = "macos", windows)))]
    None
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn battery() -> Option<(u8, bool)> {
    use starship_battery::{Manager, State, units::ratio::percent};
    let battery = Manager::new().ok()?.batteries().ok()?.flatten().next()?;
    let charging = matches!(battery.state(), State::Charging | State::Full);
    Some((battery.state_of_charge().get::<percent>().round().clamp(0.0, 100.0) as u8, charging))
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn battery() -> Option<(u8, bool)> {
    None
}

/// Saca la dirección Bluetooth de un identificador de Windows como
/// `…\bthenum#{0000110b-…}_vid&0002054c_pid&0df0#7&1c2d3e4f&0&AC800A112233_C00000000#{…}`.
#[cfg_attr(not(windows), allow(dead_code))]
fn address_in_device_id(id: &str) -> Option<String> {
    let lower = id.to_ascii_lowercase();
    lower.contains("bth").then_some(())?;
    lower.split(['&', '#', '\\', '_']).find_map(|part| {
        let hex = part.len() == 12 && part.bytes().all(|b| b.is_ascii_hexdigit());
        (hex && part != "000000000000").then(|| nexo_core::normalize_address(part)).flatten()
    })
}

#[cfg(test)]
#[test]
fn finds_the_address_in_a_windows_device_id() {
    let id = r"{2}.\\?\bthenum#{0000110b-0000-1000-8000-00805f9b34fb}_vid&0002054c_pid&0df0#7&1c2d3e4f&0&AC800A112233_C00000000#{6994ad04-93ef-11d0-a3cc-00a0c9223196}\sink";
    assert_eq!(address_in_device_id(id).as_deref(), Some("AC:80:0A:11:22:33"));
    let hfp = r"{2}.\\?\bthhfenum#bthhfpaudio#8&2f8b1c&0&97#{6994ad04-93ef-11d0-a3cc-00a0c9223196}\sink";
    assert_eq!(address_in_device_id(hfp), None);
    assert_eq!(address_in_device_id(r"{2}.\\?\hdaudio#func_01&AC800A112233"), None);
}
