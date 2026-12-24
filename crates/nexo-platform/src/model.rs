//! Marca y modelo del equipo, para dibujarlo como es.

use crate::Model;

/// Junta los campos de la BIOS y añade el tipo de caja (SMBIOS, tabla 3) cuando dice algo.
#[cfg(any(windows, target_os = "linux", test))]
fn describe(fields: &[String], chassis: u32) -> Model {
    let mut name = fields.iter().map(|f| f.trim()).filter(|f| !f.is_empty()).collect::<Vec<_>>().join(" ");
    match chassis {
        13 => name.push_str(" (all-in-one)"),
        35 | 36 => name.push_str(" (mini pc)"),
        _ => {}
    }
    Model { name, desktop: matches!(chassis, 3..=7 | 13 | 15 | 16 | 24 | 35 | 36) }
}

#[cfg(target_os = "linux")]
pub fn read() -> Model {
    let text = |path: String| std::fs::read_to_string(path).unwrap_or_default().trim_end_matches('\0').to_owned();
    let dmi = |field| text(format!("/sys/class/dmi/id/{field}"));
    let mut fields = ["sys_vendor", "product_family", "product_name", "product_version"].map(dmi).to_vec();
    // Las placas ARM, como Raspberry Pi, no tienen BIOS.
    fields.push(text("/sys/firmware/devicetree/base/model".into()));
    describe(&fields, dmi("chassis_type").trim().parse().unwrap_or(0))
}

#[cfg(windows)]
pub fn read() -> Model {
    use windows::{
        Win32::{
            Foundation::ERROR_SUCCESS,
            System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW},
        },
        core::{HSTRING, w},
    };
    let key = w!("HARDWARE\\DESCRIPTION\\System\\BIOS");
    let text = |field: &str| {
        let mut buf = [0u16; 256];
        let mut len = size_of_val(&buf) as u32;
        // SAFETY: `len` es el tamaño real del búfer; Windows termina siempre el texto en cero.
        let res = unsafe {
            let out = Some(buf.as_mut_ptr().cast());
            RegGetValueW(HKEY_LOCAL_MACHINE, key, &HSTRING::from(field), RRF_RT_REG_SZ, None, out, Some(&mut len))
        };
        if res != ERROR_SUCCESS {
            return String::new();
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    };
    let mut chassis = 0u32;
    let mut len = size_of::<u32>() as u32;
    // SAFETY: `chassis` tiene los cuatro bytes que ocupa un DWORD. Si falla, se queda en cero.
    let _ = unsafe {
        let out = Some((&raw mut chassis).cast());
        RegGetValueW(HKEY_LOCAL_MACHINE, key, w!("EnclosureType"), RRF_RT_REG_DWORD, None, out, Some(&mut len))
    };
    describe(&["SystemManufacturer", "SystemFamily", "SystemProductName", "SystemVersion"].map(text), chassis)
}

/// Los Mac con chip de Apple llevan su nombre comercial en el árbol de dispositivos
/// («MacBook Pro (14-inch, Nov 2023)»); los de Intel lo dicen en `hw.model` («MacBookPro16,1»).
#[cfg(target_os = "macos")]
pub fn read() -> Model {
    let name = product_name().unwrap_or_else(|| sysctl(c"hw.model"));
    Model { name, desktop: false }
}

#[cfg(target_os = "macos")]
fn product_name() -> Option<String> {
    use objc2_core_foundation::{CFData, CFString};
    use objc2_io_kit::{IOObjectRelease, IORegistryEntryCreateCFProperty, IORegistryEntryFromPath};
    let mut path = [0; 512];
    for (to, from) in path.iter_mut().zip(c"IODeviceTree:/product".to_bytes()) {
        *to = *from as _;
    }
    // SAFETY: la ruta mide lo que pide IOKit y termina en cero; el objeto existe y se suelta una vez.
    let value = unsafe {
        let entry = IORegistryEntryFromPath(0, &mut path);
        if entry == 0 {
            return None;
        }
        let value = IORegistryEntryCreateCFProperty(entry, Some(&CFString::from_str("product-name")), None, 0);
        IOObjectRelease(entry);
        value?
    };
    let data = value.downcast::<CFData>().ok()?;
    let text = String::from_utf8_lossy(&data.to_vec()).trim_end_matches('\0').to_owned();
    (!text.is_empty()).then_some(text)
}

#[cfg(target_os = "macos")]
fn sysctl(name: &std::ffi::CStr) -> String {
    let mut buf = [0u8; 128];
    let mut len = buf.len();
    // SAFETY: `len` es el tamaño real del búfer y el sistema lo ajusta a lo escrito.
    let res = unsafe { libc::sysctlbyname(name.as_ptr(), buf.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) };
    let text = if res == 0 { &buf[..len.min(buf.len())] } else { &[] };
    String::from_utf8_lossy(text).trim_end_matches('\0').to_owned()
}

#[cfg(test)]
#[test]
fn a_tower_on_a_ups_is_still_a_desktop() {
    let fields = ["Dell Inc.", "OptiPlex", " OptiPlex 7010 ", ""].map(String::from);
    let tower = describe(&fields, 3);
    assert_eq!((tower.name.as_str(), tower.desktop), ("Dell Inc. OptiPlex OptiPlex 7010", true));
    assert!(!describe(&fields, 10).desktop);
    assert!(describe(&fields, 35).name.ends_with("(mini pc)"));
}
