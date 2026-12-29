use std::{collections::BTreeMap, net::SocketAddr, path::{Path, PathBuf}};

use serde::{Deserialize, Serialize};

use crate::{
    error::Result,
    family::Family,
    headset::Choices,
    identity::{DeviceId, write_private},
    network::Spot,
    protocol::{Form, Platform},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Hidden,
    #[default]
    Trusted,
    /// Cualquiera en la red, durante diez minutos.
    Everyone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DevicePrefs {
    pub clipboard: bool,
    pub auto_accept: bool,
    pub headsets: bool,
}

impl DevicePrefs {
    /// Para el equipo de otra persona: puede enviar archivos, preguntando, y nada más.
    pub(crate) const GUEST: Self = Self { clipboard: false, auto_accept: false, headsets: false };
}

impl Default for DevicePrefs {
    fn default() -> Self {
        Self { clipboard: true, auto_accept: true, headsets: true }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Trusted {
    pub name: String,
    pub platform: Platform,
    pub form: Form,
    /// Familia que dice tener, y la que ha elegido la persona en este equipo.
    pub look: String,
    pub custom_look: Option<String>,
    pub prefs: DevicePrefs,
    /// Última dirección que funcionó en la red local: permite reconectar en redes que bloquean mDNS.
    pub last_addr: Option<SocketAddr>,
    /// Última que funcionó por un túnel o por internet.
    pub far_addr: Option<SocketAddr>,
    /// Las que ha contado, si es de la misma persona. El instante es de su reloj: solo ordena sus propios mensajes.
    pub spots: Vec<Spot>,
    pub spots_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Settings {
    pub name: String,
    pub downloads: PathBuf,
    #[serde(default)]
    pub visibility: Visibility,
    #[serde(default = "yes")]
    pub clipboard: bool,
    #[serde(default = "yes")]
    pub follow_audio: bool,
    /// Instalar sola las versiones nuevas.
    #[serde(default = "yes")]
    pub auto_update: bool,
    /// Aspecto elegido para este equipo; sin elegir, el que se detecte.
    #[serde(default)]
    pub look: Option<String>,
    /// Aspecto elegido para cada par de cascos, por dirección.
    #[serde(default)]
    pub headset_looks: BTreeMap<String, String>,
    /// Qué cascos se comparten.
    #[serde(default)]
    pub headset_choices: Choices,
    #[serde(default)]
    pub trusted: BTreeMap<DeviceId, Trusted>,
    /// Cuáles de ellos son de la misma persona, y los que lo fueron.
    #[serde(default)]
    pub family: Family,
}

fn yes() -> bool {
    true
}

impl Settings {
    pub fn load(dir: &Path, name: String, downloads: PathBuf) -> Result<Self> {
        let path = dir.join("settings.json");
        match std::fs::read(&path) {
            Ok(raw) => match serde_json::from_slice(&raw) {
                Ok(s) => return Ok(s),
                Err(e) => {
                    // Se aparta en vez de sobrescribirlo: contiene los emparejados.
                    tracing::error!("settings.json dañado ({e}); se guarda como settings.bad.json");
                    std::fs::rename(&path, dir.join("settings.bad.json"))?;
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        Ok(Self {
            name,
            downloads,
            visibility: Visibility::Trusted,
            clipboard: true,
            follow_audio: true,
            auto_update: true,
            look: None,
            headset_looks: BTreeMap::new(),
            headset_choices: Choices::default(),
            trusted: BTreeMap::new(),
            family: Family::default(),
        })
    }

    pub fn save(&self, dir: &Path) {
        let raw = serde_json::to_vec_pretty(self).expect("ajustes serializables");
        if let Err(e) = write_private(&dir.join("settings.json"), &raw) {
            tracing::error!("no se pudieron guardar los ajustes: {e}");
        }
    }
}
