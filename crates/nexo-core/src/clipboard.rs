use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ClipContent {
    Text {
        text: String,
    },
    Image {
        width: u32,
        height: u32,
        #[serde(with = "serde_bytes")]
        png: Vec<u8>,
    },
}

impl std::fmt::Debug for ClipContent {
    // El contenido copiado nunca debe acabar en un log.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Text { text } => write!(f, "Text({} bytes)", text.len()),
            Self::Image { width, height, .. } => write!(f, "Image({width}x{height})"),
        }
    }
}

impl ClipContent {
    pub fn text(s: impl Into<String>) -> Self {
        Self::Text { text: s.into() }
    }

    /// Huella estable aunque Windows convierta los saltos de línea.
    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        match self {
            Self::Text { text } => *blake3::hash(text.replace("\r\n", "\n").as_bytes()).as_bytes(),
            Self::Image { png, .. } => *blake3::hash(png).as_bytes(),
        }
    }

    pub(crate) fn within_limits(&self) -> bool {
        match self {
            Self::Text { text } => !text.is_empty() && text.len() <= 2 << 20,
            Self::Image { png, .. } => png.len() <= 24 << 20,
        }
    }
}

pub enum ClipRead {
    Empty,
    /// Marcado como confidencial por un gestor de contraseñas: ni se lee ni se envía.
    Concealed,
    Content(ClipContent),
}

/// Portapapeles del sistema. Las llamadas se hacen fuera del runtime asíncrono.
pub trait Clipboard: Send + Sync {
    /// Contador barato que cambia con cada copia, si el sistema lo ofrece.
    fn change_count(&self) -> Option<u64> {
        None
    }
    fn read(&self) -> ClipRead;
    fn write(&self, content: &ClipContent) -> std::io::Result<()>;
}
