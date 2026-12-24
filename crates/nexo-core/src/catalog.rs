//! Qué dibujo le toca a cada aparato. De la descripción que da el sistema («LENOVO ThinkPad X1…»,
//! «iPhone18,1», «WH-1000XM5») sale una familia, y solo la familia viaja a los demás equipos:
//! ni el modelo exacto ni nada que identifique el aparato.

use crate::protocol::{Form, Platform};

/// `(palabras que deben aparecer todas, familia)`. Gana la primera regla que se cumple.
type Rules = &'static [(&'static [&'static str], &'static str)];

const MAC: Rules = &[
    (&["macbook pro"], "macbook-pro"),
    (&["macbookpro"], "macbook-pro"),
    (&["macbook"], "macbook-air"),
    (&["imac"], "imac"),
    (&["mac mini"], "mac-mini"),
    (&["macmini"], "mac-mini"),
    (&["mac studio"], "mac-studio"),
    (&["mac pro"], "mac-studio"),
    (&["macpro"], "mac-studio"),
];

const HANDHELD: Rules = &[
    (&["rog ally"], "rog-ally"),
    (&["rog xbox ally"], "rog-ally"),
    (&["valve", "jupiter"], "steam-deck"),
    (&["valve", "galileo"], "steam-deck"),
    (&["steam deck"], "steam-deck"),
    (&["legion go"], "steam-deck"),
    (&["msi", "claw"], "steam-deck"),
];

const LAPTOP: Rules = &[
    (&["surface pro"], "surface-pro"),
    (&["surface go"], "surface-pro"),
    (&["surface"], "surface-laptop"),
    (&["thinkpad"], "thinkpad"),
    (&["legion"], "lenovo-legion"),
    (&["lenovo", "loq"], "lenovo-legion"),
    (&["ideapad gaming"], "lenovo-legion"),
    (&["lenovo"], "lenovo-yoga"),
    (&["alienware"], "alienware"),
    (&["dell", "xps"], "dell-xps"),
    (&["dell", "premium"], "dell-xps"),
    (&["dell", "precision"], "dell-xps"),
    (&["dell", "g15"], "gaming"),
    (&["dell", "g16"], "gaming"),
    (&["dell"], "dell"),
    (&["rog "], "asus-rog"),
    (&["asus", "tuf"], "gaming"),
    (&["asus", "vivobook"], "asus-vivobook"),
    (&["asus"], "asus-zenbook"),
    (&["razer"], "razer-blade"),
    (&["omen"], "gaming"),
    (&["victus"], "gaming"),
    (&["hp", "spectre"], "hp-spectre"),
    (&["hp", "omnibook ultra"], "hp-spectre"),
    (&["hp", "dragonfly"], "hp-spectre"),
    (&["hewlett"], "hp"),
    (&["hp "], "hp"),
    (&["samsung"], "galaxy-book"),
    (&["lg electronics"], "lg-gram"),
    (&["predator"], "gaming"),
    (&["nitro"], "gaming"),
    (&["micro-star"], "gaming"),
    (&["gigabyte"], "gaming"),
    (&["aorus"], "gaming"),
    (&["gaming"], "gaming"),
];

const DESKTOP: Rules = &[
    (&["qemu"], "desktop"),
    (&["virtualbox"], "desktop"),
    (&["vmware"], "desktop"),
    (&["virtual machine"], "desktop"),
    (&["all-in-one"], "todo-en-uno"),
    (&["surface studio"], "todo-en-uno"),
    (&["mini pc"], "mini-pc"),
    (&["raspberry pi"], "mini-pc"),
    (&["tiny"], "mini-pc"),
    (&[" nuc"], "mini-pc"),
    (&["beelink"], "mini-pc"),
    (&["azw"], "mini-pc"),
    (&["minisforum"], "mini-pc"),
    (&["alienware"], "torre-alien"),
    (&["omen"], "torre-malla"),
    (&["victus"], "torre-malla"),
    (&["legion"], "torre-malla"),
    (&["predator"], "torre-malla"),
    (&["nitro"], "torre-malla"),
    (&["dell"], "torre-sobria"),
    (&["hewlett"], "torre-sobria"),
    (&["hp "], "torre-sobria"),
    (&["lenovo"], "torre-sobria"),
    (&["acer"], "torre-sobria"),
    (&["fujitsu"], "torre-sobria"),
];

const PHONE: Rules = &[
    (&["iphone se"], "iphone-se"),
    (&["iphone 8"], "iphone-se"),
    (&["iphone air"], "iphone-air"),
    (&["iphone 17 pro"], "iphone-17-pro"),
    (&["iphone 18 pro"], "iphone-17-pro"),
    (&["iphone", " pro"], "iphone-pro"),
    (&["iphone 11"], "iphone-notch"),
    (&["iphone 12"], "iphone-notch"),
    (&["iphone 13"], "iphone-notch"),
    (&["iphone 14"], "iphone-notch"),
    (&["iphone 15"], "iphone-notch"),
    (&["iphone x"], "iphone-notch"),
    (&["iphone"], "iphone"),
    (&["galaxy", "flip"], "galaxy-flip"),
    (&["sm-f7"], "galaxy-flip"),
    (&["galaxy", "fold"], "galaxy-fold"),
    (&["sm-f9"], "galaxy-fold"),
    (&["galaxy", "ultra"], "galaxy-ultra"),
    (&["sm-s908"], "galaxy-ultra"),
    (&["sm-s918"], "galaxy-ultra"),
    (&["sm-s928"], "galaxy-ultra"),
    (&["sm-s938"], "galaxy-ultra"),
    (&["sm-s948"], "galaxy-ultra"),
    (&["samsung"], "galaxy-s"),
    (&["galaxy"], "galaxy-s"),
    (&["pixel", "fold"], "galaxy-fold"),
    (&["pixel 6"], "pixel-visor"),
    (&["pixel 7"], "pixel-visor"),
    (&["pixel 8"], "pixel-visor"),
    (&["pixel"], "pixel"),
    (&["xiaomi", "ultra"], "xiaomi-ultra"),
    (&["xiaomi"], "xiaomi"),
    (&["redmi"], "xiaomi"),
    (&["poco"], "xiaomi"),
    (&["oneplus"], "oneplus"),
    (&["nothing"], "nothing"),
    (&["motorola"], "motorola"),
    (&["moto "], "motorola"),
    (&["xperia"], "xperia"),
    (&["sony"], "xperia"),
];

const TABLET: Rules = &[(&["ipad"], "ipad-pro"), (&["samsung"], "galaxy-tab"), (&["galaxy"], "galaxy-tab"), (&["surface"], "surface-pro")];

const HEADSET: Rules = &[
    (&["airpods", "max"], "airpods-max"),
    (&["airpods", "pro"], "airpods-pro"),
    (&["airpods"], "airpods"),
    (&["galaxy buds"], "galaxy-buds"),
    (&["pixel buds"], "pixel-buds"),
    (&["nothing headphone"], "nothing-headphone"),
    (&["nothing"], "nothing-ear"),
    (&["cmf", "headphone"], "nothing-headphone"),
    (&["cmf"], "nothing-ear"),
    (&["wh-"], "sony-xm"),
    (&["ult wear"], "sony-xm"),
    (&["wf-"], "sony-wf"),
    (&["linkbuds"], "sony-wf"),
    (&["bose", "buds"], "bose-buds"),
    (&["bose", "sport"], "bose-buds"),
    (&["bose"], "bose-qc"),
    (&["beats", "buds"], "beats-buds"),
    (&["beats", "fit"], "beats-buds"),
    (&["powerbeats"], "beats-buds"),
    (&["beats"], "beats"),
    (&["momentum true"], "earbuds"),
    (&["momentum tw"], "earbuds"),
    (&["momentum"], "sennheiser"),
    (&["sennheiser"], "sennheiser"),
    (&["accentum"], "sennheiser"),
    (&["marshall", "motif"], "earbuds"),
    (&["marshall", "minor"], "earbuds"),
    (&["minor iv"], "earbuds"),
    (&["marshall"], "marshall"),
    (&["major iv"], "marshall"),
    (&["major v"], "marshall"),
    (&["monitor i"], "marshall"),
    (&["jbl", "buds"], "jbl-buds"),
    (&["jbl", "tws"], "jbl-buds"),
    (&["jbl", "beam"], "jbl-buds"),
    (&["jbl", "flex"], "jbl-buds"),
    (&["jbl"], "jbl"),
    (&["arctis"], "headset-gaming"),
    (&["steelseries"], "headset-gaming"),
    (&["hyperx"], "headset-gaming"),
    (&["logitech"], "headset-gaming"),
    (&["razer"], "headset-gaming"),
    (&["blackshark"], "headset-gaming"),
    (&["corsair"], "headset-gaming"),
    (&["astro a"], "headset-gaming"),
    (&["buds"], "earbuds"),
    (&["earpods"], "earbuds"),
    (&["tws"], "earbuds"),
    (&["airdots"], "earbuds"),
    (&["earfun"], "earbuds"),
    (&["liberty"], "earbuds"),
];

fn first(rules: Rules, text: &str) -> Option<&'static str> {
    rules.iter().find(|(words, _)| words.iter().all(|w| text.contains(w))).map(|(_, look)| *look)
}

/// Familia de un equipo a partir de lo que dice de sí mismo.
pub fn device(model: &str, platform: Platform, form: Form) -> &'static str {
    let text = model.to_lowercase();
    let known = match platform {
        Platform::Macos => mac_identifier(&text).or_else(|| first(MAC, &text)),
        Platform::Ios => iphone_identifier(&text).or_else(|| first(TABLET, &text)).or_else(|| first(PHONE, &text)),
        Platform::Android if form == Form::Tablet => first(TABLET, &text),
        Platform::Android => first(PHONE, &text),
        _ => first(HANDHELD, &text).or_else(|| match form {
            // Una torre montada por piezas no dice qué caja lleva: se propone una y la persona la cambia.
            Form::Desktop => first(DESKTOP, &text).or((!text.trim().is_empty()).then_some("torre-pecera")),
            _ => first(LAPTOP, &text),
        }),
    };
    known.unwrap_or(match (platform, form) {
        (Platform::Macos, Form::Desktop) => "imac",
        (Platform::Macos, _) => "macbook-pro",
        (Platform::Ios, Form::Phone) => "phone-ios",
        (_, Form::Phone) => "phone-android",
        (_, Form::Tablet) => "tablet",
        (_, Form::Laptop) => "laptop",
        (_, Form::Desktop) => "desktop",
    })
}

/// Familia de unos cascos por su nombre Bluetooth.
pub fn headset(name: &str) -> &'static str {
    first(HEADSET, &name.to_lowercase()).unwrap_or("headphones")
}

/// Los demás equipos pueden mandar cualquier cosa: solo se admite algo con forma de familia.
pub(crate) fn clean(look: &str) -> String {
    let ok = look.len() <= 32 && look.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if ok { look.to_owned() } else { String::new() }
}

fn numbers(text: &str, prefix: &str) -> Option<(u32, u32)> {
    let (major, minor) = text.trim().strip_prefix(prefix)?.split_once(',')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Desde 2022 los Mac se identifican como «Mac16,12», sin decir de qué tipo son.
fn mac_identifier(text: &str) -> Option<&'static str> {
    Some(match numbers(text, "mac")? {
        (14, 2 | 15) | (15, 12 | 13) | (16, 12 | 13) => "macbook-air",
        (14, 3 | 12) | (16, 10 | 11) => "mac-mini",
        (13, _) | (14, 8 | 13 | 14) | (15, 14) | (16, 9) => "mac-studio",
        (15, 4 | 5) | (16, 2 | 3) => "imac",
        (14, _) | (15, _) | (16, _) => "macbook-pro",
        _ => return None,
    })
}

fn iphone_identifier(text: &str) -> Option<&'static str> {
    Some(match numbers(text, "iphone")? {
        (..=9, _) | (10, 1 | 2 | 4 | 5) | (12, 8) | (14, 6) => "iphone-se",
        (12, 3 | 5) | (13, 3 | 4) | (14, 2 | 3) | (15, 2 | 3) | (16, 1 | 2) | (17, 1 | 2) => "iphone-pro",
        (10..=16, _) | (17, 5) => "iphone-notch",
        (17, _) | (18, 3) => "iphone",
        (18, 4) => "iphone-air",
        _ => "iphone-17-pro",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_computers() {
        use Form::{Desktop, Laptop};
        use Platform::{Linux, Macos, Windows};
        for (model, platform, form, want) in [
            ("MacBook Pro (14-inch, Nov 2023)", Macos, Laptop, "macbook-pro"),
            ("MacBook Air (13-inch, M3, 2024)", Macos, Laptop, "macbook-air"),
            ("MacBookAir10,1", Macos, Laptop, "macbook-air"),
            ("Mac16,12", Macos, Laptop, "macbook-air"),
            ("Mac15,3", Macos, Laptop, "macbook-pro"),
            ("Mac16,10", Macos, Desktop, "mac-mini"),
            ("iMac21,1", Macos, Desktop, "imac"),
            ("Mac Studio (2025)", Macos, Desktop, "mac-studio"),
            ("Mac mini (2024)", Macos, Desktop, "mac-mini"),
            ("MacBook Air (13-inch, M4, 2025)", Macos, Desktop, "macbook-air"),
            ("Mac99,1", Macos, Laptop, "macbook-pro"),
            ("LENOVO ThinkPad X1 Carbon Gen 11 21HMCTO1WW", Windows, Laptop, "thinkpad"),
            ("LENOVO Yoga Pro 7 14ARP8 82Y8", Windows, Laptop, "lenovo-yoga"),
            ("LENOVO Legion Pro 5 16IRX8 82WK", Windows, Laptop, "lenovo-legion"),
            ("LENOVO Legion Go 8APU1 83E1", Windows, Laptop, "steam-deck"),
            ("Dell Inc. XPS XPS 13 9310", Linux, Laptop, "dell-xps"),
            ("Dell Inc. Latitude Latitude 7420", Windows, Laptop, "dell"),
            ("Alienware Alienware m15 R6", Windows, Laptop, "alienware"),
            ("ASUSTeK COMPUTER INC. ROG Zephyrus G14 GA402RJ", Windows, Laptop, "asus-rog"),
            ("ASUSTeK COMPUTER INC. ROG Ally RC71L_RC71L", Windows, Laptop, "rog-ally"),
            ("ASUSTeK COMPUTER INC. ZenBook UX425EA_UX425EA", Windows, Laptop, "asus-zenbook"),
            ("ASUSTeK COMPUTER INC. Vivobook_ASUSLaptop X1502ZA", Windows, Laptop, "asus-vivobook"),
            ("HP HP Spectre x360 2-in-1 Laptop 14-ef0xxx", Windows, Laptop, "hp-spectre"),
            ("HP HP EliteBook 840 14 inch G10 Notebook PC", Windows, Laptop, "hp"),
            ("HP OMEN by HP Laptop 16-c0xxx", Windows, Laptop, "gaming"),
            ("Microsoft Corporation Surface Surface Laptop 5", Windows, Laptop, "surface-laptop"),
            ("Microsoft Corporation Surface Surface Pro 9", Windows, Laptop, "surface-pro"),
            ("Razer Razer Blade Blade 14 - RZ09-0427", Windows, Laptop, "razer-blade"),
            ("SAMSUNG ELECTRONICS CO., LTD. Galaxy Book2 Pro 950XED", Windows, Laptop, "galaxy-book"),
            ("Valve Jupiter", Linux, Laptop, "steam-deck"),
            ("HUAWEI MACHD-WXX9", Windows, Laptop, "laptop"),
            ("Dell Inc. OptiPlex OptiPlex 7010", Windows, Desktop, "torre-sobria"),
            ("Alienware Alienware Aurora R16", Windows, Desktop, "torre-alien"),
            ("HP HP All-in-One 27-cr0xxx", Windows, Desktop, "todo-en-uno"),
            ("Intel(R) Client Systems NUC12WSKi7 (Mini PC)", Linux, Desktop, "mini-pc"),
            // Una torre montada por piezas dice solo la placa.
            ("Micro-Star International Co., Ltd. To be filled by O.E.M. MS-7C91", Windows, Desktop, "torre-pecera"),
            ("ASUS System Product Name", Linux, Desktop, "torre-pecera"),
            ("Raspberry Pi 5 Model B Rev 1.0", Linux, Desktop, "mini-pc"),
            ("QEMU Standard PC (Q35 + ICH9, 2009)", Linux, Desktop, "desktop"),
            ("", Linux, Desktop, "desktop"),
            ("", Windows, Laptop, "laptop"),
        ] {
            assert_eq!(device(model, platform, form), want, "{model}");
        }
    }

    #[test]
    fn recognises_phones_and_tablets() {
        use Form::{Phone, Tablet};
        use Platform::{Android, Ios};
        for (model, platform, form, want) in [
            ("iPhone18,1", Ios, Phone, "iphone-17-pro"),
            ("iPhone19,2", Ios, Phone, "iphone-17-pro"),
            ("iPhone18,3", Ios, Phone, "iphone"),
            ("iPhone18,4", Ios, Phone, "iphone-air"),
            ("iPhone17,2", Ios, Phone, "iphone-pro"),
            ("iPhone17,3", Ios, Phone, "iphone"),
            ("iPhone15,2", Ios, Phone, "iphone-pro"),
            ("iPhone14,5", Ios, Phone, "iphone-notch"),
            ("iPhone14,6", Ios, Phone, "iphone-se"),
            ("iPad16,3", Ios, Tablet, "ipad-pro"),
            ("samsung SM-S938B", Android, Phone, "galaxy-ultra"),
            ("samsung SM-S931B", Android, Phone, "galaxy-s"),
            ("samsung SM-F766B", Android, Phone, "galaxy-flip"),
            ("samsung SM-F966B", Android, Phone, "galaxy-fold"),
            ("samsung SM-X910", Android, Tablet, "galaxy-tab"),
            ("Google Pixel 10 Pro", Android, Phone, "pixel"),
            ("Google Pixel 7a", Android, Phone, "pixel-visor"),
            ("Xiaomi 15 Ultra", Android, Phone, "xiaomi-ultra"),
            ("Redmi Note 14", Android, Phone, "xiaomi"),
            ("OnePlus CPH2653", Android, Phone, "oneplus"),
            ("Nothing A065", Android, Phone, "nothing"),
            ("OPPO CPH2551", Android, Phone, "phone-android"),
        ] {
            assert_eq!(device(model, platform, form), want, "{model}");
        }
    }

    #[test]
    fn recognises_headsets() {
        for (name, want) in [
            ("WH-1000XM5", "sony-xm"),
            ("WF-1000XM5", "sony-wf"),
            ("AirPods Pro de Ana", "airpods-pro"),
            ("AirPods Max", "airpods-max"),
            ("AirPods", "airpods"),
            ("Bose QC Ultra Headphones", "bose-qc"),
            ("Bose QC Ultra Earbuds", "bose-buds"),
            ("Beats Studio Pro", "beats"),
            ("Beats Studio Buds +", "beats-buds"),
            ("MOMENTUM 4", "sennheiser"),
            ("MAJOR V", "marshall"),
            ("JBL TUNE770NC", "jbl"),
            ("JBL Live Buds 3", "jbl-buds"),
            ("Galaxy Buds3 Pro (1A2B)", "galaxy-buds"),
            ("Nothing Ear (a)", "nothing-ear"),
            ("Nothing Headphone (1)", "nothing-headphone"),
            ("Arctis Nova Pro Wireless", "headset-gaming"),
            ("Redmi Buds 6", "earbuds"),
            ("Cascos de Ana", "headphones"),
        ] {
            assert_eq!(headset(name), want, "{name}");
        }
    }

    /// Una familia sin dibujo dejaría un hueco en la pantalla.
    #[test]
    fn every_family_has_a_drawing() {
        let art: serde_json::Value =
            serde_json::from_str(include_str!("../../../apps/desktop/src/art/art.json")).unwrap();
        for (_, look) in [MAC, HANDHELD, LAPTOP, DESKTOP, PHONE, TABLET, HEADSET].into_iter().flatten() {
            assert!(art.get(look).is_some(), "falta el dibujo de {look}");
        }
        for look in ["phone-ios", "phone-android", "tablet", "laptop", "desktop", "headphones", "torre-pecera"] {
            assert!(art.get(look).is_some(), "falta el dibujo de {look}");
        }
    }

    #[test]
    fn rejects_strange_families() {
        assert_eq!(clean("thinkpad"), "thinkpad");
        assert_eq!(clean("../../etc"), "");
        assert_eq!(clean(&"a".repeat(33)), "");
    }
}
