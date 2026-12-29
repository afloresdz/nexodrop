//! Mensajes entre dispositivos. Cada petición viaja en su propio stream QUIC.

use serde::{Deserialize, Serialize};

use crate::{audio::Headset, clipboard::ClipContent, family::Relative, headset::Choices, identity::DeviceId};

/// Límite para desconocidos y para dispositivos emparejados (caben imágenes copiadas).
pub(crate) const LIMIT_STRANGER: usize = 1 << 20;
pub(crate) const LIMIT_TRUSTED: usize = 32 << 20;
pub const MAX_FILES: usize = 20_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Macos,
    Windows,
    Linux,
    Ios,
    Android,
    #[default]
    #[serde(other)]
    Unknown,
}

impl Platform {
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Macos
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "ios") {
            Self::Ios
        } else if cfg!(target_os = "android") {
            Self::Android
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else {
            Self::Unknown
        }
    }
}

/// Qué silueta dibuja la interfaz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Phone,
    Tablet,
    #[default]
    Laptop,
    #[serde(other)]
    Desktop,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub name: String,
    pub platform: Platform,
    pub form: Form,
    /// Familia del aparato («thinkpad», «pixel»…), para dibujarlo. Nunca el modelo exacto.
    pub look: String,
    pub battery: Option<u8>,
    pub charging: bool,
    pub headsets: Vec<Headset>,
    /// Qué cascos se comparten, según la persona. Solo entre sus equipos.
    pub headset_choices: Choices,
    /// Crece con cada envío: los estados van por flujos distintos y pueden adelantarse.
    pub seq: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clip {
    pub id: u64,
    pub origin: DeviceId,
    /// Reloj de Lamport: ante dos copias casi simultáneas gana la misma en todas partes.
    pub clock: u64,
    pub content: ClipContent,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OfferedFile {
    pub path: String,
    pub size: u64,
    pub modified: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) enum Request {
    Status(Status),
    Pair {
        commit: [u8; 32],
        name: String,
        platform: Platform,
        form: Form,
        /// Sabe unirse a una familia. Las versiones anteriores solo emparejan de dos en dos.
        #[serde(default)]
        family: bool,
    },
    Clip(Clip),
    Offer { transfer: u64, name: String, files: Vec<OfferedFile> },
    ReleaseHeadset { address: String, auto: bool },
    TakeHeadset { address: String },
    OpenUrl { url: String },
    Unpair,
    /// La familia que conoce quien pregunta; se contesta con la propia.
    Family(Vec<Relative>),
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) enum Reply {
    Ok,
    Status(Status),
    Err(String),
    Family(Vec<Relative>),
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) enum PairMsg {
    Nonce {
        nonce: [u8; 32],
        name: String,
        platform: Platform,
        form: Form,
        #[serde(default)]
        family: bool,
    },
    Reveal { nonce: [u8; 32] },
    Verdict(bool),
    /// Tras aceptar, si los dos saben de familias: si el otro equipo es de la misma persona, la marca más alta que
    /// conoce y la que tiene en su familia (0 sin familia).
    Own { mine: bool, clock: u64, mark: u64 },
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) enum OfferReply {
    /// Bytes que el receptor ya tiene de cada archivo, para reanudar. Con `tcp`, los espera también en ese puerto.
    Accept {
        offsets: Vec<u64>,
        #[serde(default)]
        tcp: Option<u16>,
    },
    Decline,
    Done,
    Failed(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct FileHead {
    pub transfer: u64,
    pub index: u32,
}
