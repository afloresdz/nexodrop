use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Headset {
    /// Dirección Bluetooth normalizada: identifica los mismos cascos en cada equipo.
    pub address: String,
    pub name: String,
    pub connected: bool,
    #[serde(default)]
    pub battery: Option<u8>,
    /// El sistema los tiene emparejados solo por Bluetooth de bajo consumo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub low_energy: bool,
}

/// Deja una sola entrada por cada par de cascos. Un mismo sistema puede tenerlos dos veces: una por el Bluetooth de
/// siempre y otra, con otra dirección, por el de bajo consumo; y algunos auriculares, una de estas por cada oído.
/// Dos iguales por el Bluetooth de siempre son dos aparatos distintos y se respetan.
pub(crate) fn unify(list: Vec<Headset>) -> Vec<Headset> {
    let (low, classic): (Vec<_>, Vec<_>) = list.into_iter().partition(|h| h.low_energy);
    let mut out: Vec<Headset> = Vec::new();
    for h in classic.into_iter().chain(low) {
        let same = |o: &Headset| o.address == h.address || (h.low_energy && plain(&o.name) == plain(&h.name));
        match out.iter_mut().find(|o| same(o)) {
            Some(o) => {
                o.connected |= h.connected;
                o.battery = o.battery.or(h.battery);
            }
            None => out.push(h),
        }
    }
    out
}

/// El nombre sin la marca que algunos fabricantes ponen a la entrada de bajo consumo: `LE_WH-1000XM5`, `LE-Bose QC45`.
fn plain(name: &str) -> String {
    let name = name.trim().to_lowercase();
    let name = ["le_", "le-", "le "].iter().find_map(|p| name.strip_prefix(p)).unwrap_or(&name);
    let name = [" le", "_le", "-le", " (le)"].iter().find_map(|p| name.strip_suffix(p)).unwrap_or(name);
    name.trim().to_owned()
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
fn a_pair_of_headphones_is_listed_once() {
    let h = |address: &str, name: &str, connected, low_energy| Headset {
        address: address.into(), name: name.into(), connected, battery: connected.then_some(70), low_energy,
    };
    let names = |l: Vec<Headset>| l.into_iter().map(|h| (h.address, h.connected, h.battery)).collect::<Vec<_>>();
    // El mismo aparato por los dos Bluetooth, en cualquier orden.
    let both = unify(vec![h("L1", "LE_WH-1000XM5", true, true), h("C1", "WH-1000XM5", false, false)]);
    assert_eq!(names(both), [("C1".into(), true, Some(70))]);
    // Un oído cada uno.
    let buds = unify(vec![h("L1", "Galaxy Buds3 Pro", true, true), h("L2", "Galaxy Buds3 Pro", true, true)]);
    assert_eq!(names(buds).len(), 1);
    // Los de dos personas, del mismo modelo, siguen siendo dos.
    let two = unify(vec![h("C1", "WH-1000XM5", true, false), h("C2", "WH-1000XM5", false, false)]);
    assert_eq!(names(two).len(), 2);
    // Repetidos con la misma dirección.
    assert_eq!(names(unify(vec![h("C1", "A", false, false), h("C1", "A2DP", true, false)])), [("C1".into(), true, Some(70))]);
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
