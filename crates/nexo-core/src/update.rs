//! Qué versión hay publicada y si es auténtica. Bajarla e instalarla es cosa de cada sistema.
//!
//! Junto a los instaladores hay una lista con la versión y la huella de cada uno, firmada con una clave que solo está en los secretos
//! del repositorio (`docs/FIRMA.md`). Cambiar una descarga en GitHub no basta para que una app se la instale.

use std::{
    collections::HashMap,
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

use ring::digest::{Context, SHA256, digest};
use rustls::pki_types::CertificateDer;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// La huella del certificado de quien firma, que viene con la lista.
const SIGNER: &str = include_str!("../../../apps/desktop/firma.sha256");
const RELEASES: &str = "https://github.com/afloresdz/nexodrop/releases";
const LIST: &str = "NexoDrop-version.txt";
/// La lista ocupa unos 5 KB. Leer más sería leer otra cosa.
pub const LIST_MAX: u64 = 16 * 1024;
const MB: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Release {
    pub version: String,
    pub url: String,
    pub size: u64,
    /// SHA-256, en hexadecimal.
    pub sha256: String,
}

#[derive(Deserialize)]
struct List {
    app: String,
    version: String,
    files: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    size: u64,
    sha256: String,
}

/// Si esta copia sabe quién firma. Quien compile la suya sin firmar nada deja `firma.sha256` vacío.
pub fn possible() -> bool {
    !SIGNER.trim().is_empty()
}

/// De dónde se baja la lista de la última versión publicada.
pub fn list_url() -> String {
    format!("{RELEASES}/latest/download/{LIST}")
}

/// Dónde bajarla a mano.
pub fn page() -> String {
    format!("{RELEASES}/latest")
}

/// La versión publicada, si es auténtica y más nueva que esta. `file` es el instalador de este sistema.
pub fn newer(list: &[u8], file: &str) -> Result<Option<Release>> {
    check(SIGNER, list, file, env!("CARGO_PKG_VERSION"))
}

fn check(signer: &str, list: &[u8], file: &str, current: &str) -> Result<Option<Release>> {
    let bad = |what: &str| Error::Update(what.into());
    // En la primera línea, el certificado; en la segunda, la firma, los dos en hexadecimal; y después lo firmado, tal cual.
    let mut lines = list.splitn(3, |b| *b == b'\n');
    let mut line = || lines.next().ok_or_else(|| bad("la lista está incompleta"));
    let (cert, signature, body) = (line()?, line()?, line()?);
    let cert = hex::decode(cert).map_err(|_| bad("la lista no dice quién firma"))?;
    let signature = hex::decode(signature).map_err(|_| bad("la lista no está firmada"))?;
    if !hex::encode(digest(&SHA256, &cert)).eq_ignore_ascii_case(signer.trim()) {
        return Err(bad("la firma no es de NexoDrop"));
    }
    webpki::EndEntityCert::try_from(&CertificateDer::from(cert))
        .and_then(|c| c.verify_signature(webpki::ring::RSA_PKCS1_2048_8192_SHA256, body, &signature))
        .map_err(|_| bad("la firma no es de NexoDrop"))?;

    let list: List = serde_json::from_slice(body).map_err(|_| bad("la lista no se entiende"))?;
    // Con esa clave se firman más cosas: que ninguna pase por una lista.
    if list.app != "NexoDrop" {
        return Err(bad("la lista es de otra app"));
    }
    let new = numbers(&list.version).ok_or_else(|| bad("la versión no se entiende"))?;
    if numbers(current).is_none_or(|now| new <= now) {
        return Ok(None);
    }
    let Some(entry) = list.files.get(file) else { return Ok(None) };
    if entry.size == 0 || entry.size > 500 * MB || !hex::decode(&entry.sha256).is_ok_and(|h| h.len() == 32) {
        return Err(bad("la lista no se entiende"));
    }
    let version = format!("{}.{}.{}", new[0], new[1], new[2]);
    let url = format!("{RELEASES}/download/v{version}/{file}");
    Ok(Some(Release { url, version, size: entry.size, sha256: entry.sha256.clone() }))
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|p| p.parse().ok());
    let all = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(all)
}

impl Release {
    /// Guarda lo que llega solo si es, byte a byte, lo anunciado.
    pub fn save(&self, from: impl Read, to: &Path) -> Result<()> {
        let part = to.with_extension("parte");
        let mut out = File::create(&part)?;
        // Uno de más basta para saber que no es lo que se esperaba.
        let same = self.matches(from.take(self.size + 1), &mut out)?;
        out.sync_all()?;
        drop(out);
        if !same {
            std::fs::remove_file(&part)?;
            return Err(Error::Update("la descarga no es la anunciada".into()));
        }
        Ok(std::fs::rename(part, to)?)
    }

    /// Si ya se bajó y sigue intacto.
    pub fn saved(&self, at: &Path) -> bool {
        File::open(at).is_ok_and(|f| self.matches(f, io::sink()).unwrap_or(false))
    }

    fn matches(&self, mut from: impl Read, mut to: impl Write) -> io::Result<bool> {
        let (mut hash, mut size, mut buf) = (Context::new(&SHA256), 0, vec![0; 256 * 1024]);
        loop {
            let n = from.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as u64;
            hash.update(&buf[..n]);
            to.write_all(&buf[..n])?;
        }
        Ok(size == self.size && hex::encode(hash.finish()).eq_ignore_ascii_case(&self.sha256))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // La firma y la lista las hizo `apps/desktop/lista.sh` con una clave creada como dice docs/FIRMA.md, que ya no existe.
    const TEST_SIGNER: &str = include_str!("../pruebas/firma.sha256");
    const TEST_LIST: &[u8] = include_bytes!("../pruebas/lista.txt");

    fn look(list: &[u8], file: &str, current: &str) -> Result<Option<Release>> {
        check(TEST_SIGNER, list, file, current)
    }

    #[test]
    fn only_a_signed_and_newer_version_counts() {
        let new = look(TEST_LIST, "NexoDrop-Mac.dmg", "0.9.10").unwrap().expect("es más nueva");
        assert_eq!(new.version, "0.10.2");
        assert_eq!(new.url, "https://github.com/afloresdz/nexodrop/releases/download/v0.10.2/NexoDrop-Mac.dmg");
        // Ni la misma ni una anterior: volver atrás devolvería fallos ya corregidos.
        assert_eq!(look(TEST_LIST, "NexoDrop-Mac.dmg", "0.10.2").unwrap(), None);
        assert_eq!(look(TEST_LIST, "NexoDrop-Mac.dmg", "0.11.0").unwrap(), None);
        assert_eq!(look(TEST_LIST, "NexoDrop-Linux.deb", "0.1.0").unwrap(), None);
    }

    #[test]
    fn a_touched_list_is_refused() {
        let text = String::from_utf8(TEST_LIST.to_vec()).unwrap();
        let [cert, signature, body] = text.splitn(3, '\n').collect::<Vec<_>>()[..] else { panic!("son tres líneas") };
        for fake in [
            text.replace("0.10.2", "0.10.3"),
            text.replacen(&format!("\n{}", &signature[..8]), "\n00000000", 1),
            format!("{cert}\n\n{body}"),
            format!("{signature}\n{body}"),
            body.to_owned(),
            String::new(),
            "<!DOCTYPE html>\n<html>".into(),
        ] {
            assert!(look(fake.as_bytes(), "NexoDrop-Mac.dmg", "0.1.0").is_err(), "{fake}");
        }
        // Bien firmada, pero por otro; y con el certificado de otro.
        assert!(check(SIGNER, TEST_LIST, "NexoDrop-Mac.dmg", "0.1.0").is_err());
        let other = rcgen::generate_simple_self_signed(["NexoDrop".into()]).unwrap().cert;
        let swapped = format!("{}\n{signature}\n{body}", hex::encode(other.der()));
        let mark = hex::encode(digest(&SHA256, other.der()));
        assert!(check(&mark, swapped.as_bytes(), "NexoDrop-Mac.dmg", "0.1.0").is_err());
    }

    #[test]
    fn a_download_is_kept_only_if_it_is_the_announced_one() {
        let dir = tempfile::tempdir().unwrap();
        let to = dir.path().join("app");
        let sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned(); // la de «abc»
        let one = Release { version: "1.0.0".into(), url: String::new(), size: 3, sha256 };
        for wrong in ["abd", "ab", "abcd", ""] {
            assert!(one.save(wrong.as_bytes(), &to).is_err());
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "no queda nada de {wrong:?}");
        }
        one.save("abc".as_bytes(), &to).unwrap();
        assert!(one.saved(&to));
        std::fs::write(&to, "abd").unwrap();
        assert!(!one.saved(&to));
    }
}
