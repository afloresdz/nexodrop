//! Estado completo que dibuja la interfaz. Se recalcula entero: es pequeño y así la
//! pantalla no puede quedarse desincronizada del motor.

use std::path::PathBuf;

use serde::Serialize;

use crate::{
    identity::DeviceId,
    protocol::{Form, Platform},
    store::{DevicePrefs, Visibility},
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub me: Me,
    pub devices: Vec<Device>,
    pub headsets: Vec<HeadsetView>,
    pub transfers: Vec<TransferView>,
    pub clips: Vec<ClipView>,
    pub prompts: Vec<Prompt>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub id: DeviceId,
    pub name: String,
    pub platform: Platform,
    pub form: Form,
    /// Qué dibujo le corresponde y si lo ha elegido la persona.
    pub look: String,
    pub custom_look: bool,
    pub battery: Option<u8>,
    pub charging: bool,
    pub visibility: Visibility,
    pub clipboard: bool,
    pub follow_audio: bool,
    pub downloads: PathBuf,
    pub port: u16,
    pub has_audio: bool,
    /// Tiene otros equipos de la misma persona.
    pub family: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: DeviceId,
    pub name: String,
    pub platform: Platform,
    pub form: Form,
    /// Qué dibujo le corresponde y si lo ha elegido la persona.
    pub look: String,
    pub custom_look: bool,
    pub battery: Option<u8>,
    pub charging: bool,
    pub trusted: bool,
    /// Es de la misma persona: se empareja y se quita en todos a la vez.
    pub family: bool,
    pub online: bool,
    pub prefs: DevicePrefs,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadsetView {
    pub address: String,
    pub name: String,
    pub look: String,
    pub custom_look: bool,
    pub battery: Option<u8>,
    /// Dónde están conectados ahora.
    pub on: Option<DeviceId>,
    /// Equipos que los tienen emparejados y pueden recibirlos.
    pub known: Vec<DeviceId>,
    pub moving: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TransferState {
    Waiting,
    Active,
    Done,
    Declined,
    Cancelled,
    Failed,
}

impl TransferState {
    pub fn finished(self) -> bool {
        !matches!(self, Self::Waiting | Self::Active)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferView {
    pub id: u64,
    /// Cuándo empezó, en milisegundos desde 1970.
    pub at: u64,
    pub device: DeviceId,
    pub device_name: String,
    pub outgoing: bool,
    pub title: String,
    pub files: usize,
    pub size: u64,
    pub done: u64,
    /// Bytes por segundo.
    pub rate: u64,
    pub state: TransferState,
    pub error: Option<String>,
    pub paths: Vec<PathBuf>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipView {
    pub id: u64,
    pub origin: DeviceId,
    /// Milisegundos desde 1970.
    pub at: u64,
    pub image: Option<(u32, u32)>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub id: u64,
    pub device: DeviceId,
    pub device_name: String,
    pub platform: Platform,
    pub form: Form,
    pub look: String,
    pub trusted: bool,
    pub kind: PromptKind,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PromptKind {
    #[serde(rename_all = "camelCase")]
    Pair {
        code: String,
        answered: bool,
        /// Se puede preguntar si es de la misma persona: el otro equipo lo entiende y aún no está en la familia.
        joinable: bool,
    },
    #[serde(rename_all = "camelCase")]
    Files { title: String, files: usize, size: u64 },
}
