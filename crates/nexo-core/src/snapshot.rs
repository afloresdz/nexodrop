//! Estado completo que dibuja la interfaz. Se recalcula entero: es pequeño y así la
//! pantalla no puede quedarse desincronizada del motor.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{
    identity::DeviceId,
    network::Via,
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
    pub headsets: Vec<MyHeadset>,
    /// Tiene otros equipos de la misma persona.
    pub family: bool,
    /// Una VPN de este equipo no deja pasar la red local, y por eso no se ve a los demás.
    pub lan_hidden: bool,
    /// Cómo va lo de actualizarse, si esta copia puede.
    pub update: Option<UpdateView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateView {
    /// Se instala sola cuando no se está usando.
    pub auto: bool,
    pub stage: UpdateStage,
    /// La que espera, si hay una más nueva.
    pub version: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateStage {
    /// Aún no se sabe si hay otra: no se ha mirado o no se ha podido.
    #[default]
    Idle,
    /// Esta es la última.
    Latest,
    /// Preguntando o bajándola.
    Busy,
    /// Bajada y comprobada.
    Ready,
    /// Aquí la tiene que instalar la persona.
    Manual,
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
    /// Por dónde va la conexión, si no es por la red local.
    pub via: Option<Via>,
    pub prefs: DevicePrefs,
}

/// Unos cascos emparejados con este equipo, se compartan o no.
#[derive(Clone, Debug, Serialize)]
pub struct MyHeadset {
    pub address: String,
    pub name: String,
    pub shared: bool,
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
    /// Bytes por segundo: los de ahora mismo o, si ya ha terminado, la media (0 si fue visto y no visto).
    pub rate: u64,
    /// La velocidad en cada tramo de los que ha pasado, si está en marcha. Son sesenta tramos iguales de todo el envío;
    /// los que valen 0 al principio ya estaban de un intento anterior.
    pub speeds: Vec<u64>,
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
