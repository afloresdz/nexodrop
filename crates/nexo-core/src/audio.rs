use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Headset {
    /// Dirección Bluetooth normalizada: identifica los mismos cascos en cada equipo.
    pub address: String,
    pub name: String,
    pub connected: bool,
    #[serde(default)]
    pub battery: Option<u8>,
}

/// Control de los cascos Bluetooth ya emparejados con este equipo.
/// Las llamadas pueden bloquear varios segundos; el motor las saca del runtime.
pub trait AudioRouter: Send + Sync {
    fn headsets(&self) -> std::io::Result<Vec<Headset>>;
    fn connect(&self, address: &str) -> std::io::Result<()>;
    fn disconnect(&self, address: &str) -> std::io::Result<()>;
    /// ¿Está sonando algo en este equipo?
    fn playing(&self) -> bool {
        false
    }
    /// ¿Hay una llamada en curso? Nunca se quitan los cascos en mitad de una.
    fn in_call(&self) -> bool {
        false
    }
}

/// `AC-80-0a-11-22-33`, `ac:80:…` o `AC800A112233` → `AC:80:0A:11:22:33`.
pub fn normalize_address(raw: &str) -> Option<String> {
    let hex: Vec<u8> = raw.bytes().filter(u8::is_ascii_hexdigit).map(|b| b.to_ascii_uppercase()).collect();
    (hex.len() == 12).then(|| {
        hex.chunks(2).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(":")
    })
}

#[cfg(test)]
#[test]
fn addresses_match_across_systems() {
    let want = Some("AC:80:0A:11:22:33".to_string());
    for raw in ["ac-80-0a-11-22-33", "AC:80:0A:11:22:33", "ac800a112233"] {
        assert_eq!(normalize_address(raw), want);
    }
    assert_eq!(normalize_address("ac:80"), None);
}
