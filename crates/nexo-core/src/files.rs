//! Archivos: qué se ofrece al enviar y dónde se guarda al recibir.

use std::{
    fs::File,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Mutex,
    time::UNIX_EPOCH,
};

use crate::{
    error::{Error, Result},
    identity::DeviceId,
    protocol::{MAX_FILES, OfferedFile},
};

pub(crate) struct Source {
    pub local: Local,
    pub offered: OfferedFile,
}

pub(crate) enum Local {
    Path(PathBuf),
    Open(Box<dyn FnOnce() -> std::io::Result<File> + Send>),
}

/// Un archivo sin ruta: en los móviles, las demás apps prestan su contenido, no dicen dónde está.
pub struct Shared {
    /// Nombre, con barras si va dentro de una carpeta.
    pub name: String,
    pub size: u64,
    /// Segundos desde 1970, o 0.
    pub modified: u64,
    /// Se llama cuando le toca salir, para no tener miles de archivos abiertos a la vez.
    pub open: Box<dyn FnOnce() -> std::io::Result<File> + Send>,
}

pub(crate) fn shared(files: Vec<Shared>) -> Result<Vec<Source>> {
    if files.is_empty() || files.len() > MAX_FILES {
        return Err(Error::Protocol(format!("se pueden enviar entre 1 y {MAX_FILES} archivos")));
    }
    let source = |f: Shared| Source {
        local: Local::Open(f.open),
        offered: OfferedFile { path: f.name, size: f.size, modified: f.modified },
    };
    Ok(files.into_iter().map(source).collect())
}

/// Recorre archivos y carpetas. Los enlaces simbólicos se omiten para no enviar
/// por sorpresa algo que está fuera de la carpeta elegida.
pub(crate) fn collect(paths: &[PathBuf]) -> Result<Vec<Source>> {
    let mut out = Vec::new();
    for path in paths {
        let path = std::fs::canonicalize(path)?;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or("archivo".into());
        let mut pending = vec![(path, name)];
        while let Some((path, rel)) = pending.pop() {
            let meta = std::fs::symlink_metadata(&path)?;
            if meta.is_dir() {
                for entry in std::fs::read_dir(&path)? {
                    let entry = entry?;
                    pending.push((entry.path(), format!("{rel}/{}", entry.file_name().to_string_lossy())));
                }
            } else if meta.is_file() {
                let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
                out.push(Source {
                    local: Local::Path(path),
                    offered: OfferedFile {
                        path: rel,
                        size: meta.len(),
                        modified: modified.map(|d| d.as_secs()).unwrap_or(0),
                    },
                });
                if out.len() > MAX_FILES {
                    return Err(Error::Protocol(format!("más de {MAX_FILES} archivos")));
                }
            }
        }
    }
    if out.is_empty() {
        return Err(Error::Protocol("no hay archivos que enviar".into()));
    }
    Ok(out)
}

/// Convierte una ruta recibida en componentes seguros en cualquier sistema.
pub(crate) fn sanitize(raw: &str) -> Result<Vec<String>> {
    let parts: Vec<String> = raw
        .split(['/', '\\'])
        .filter(|p| !p.is_empty() && *p != "." && *p != "..")
        .map(clean_component)
        .collect();
    if parts.is_empty() || parts.len() > 64 {
        return Err(Error::Protocol("nombre de archivo".into()));
    }
    Ok(parts)
}

fn clean_component(part: &str) -> String {
    const RESERVED: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "COM", "LPT"];
    let mut s: String = part
        .chars()
        // Los controles bidireccionales permiten disfrazar «exe.pdf»: fuera.
        .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}'))
        .map(|c| if c.is_control() || r#"<>:"|?*"#.contains(c) { '_' } else { c })
        .collect();
    while s.len() > 200 {
        // Recorta el nombre, no la extensión.
        let cut = s.rfind('.').filter(|&i| i > 0 && s.len() - i < 20).unwrap_or(s.len());
        let prev = s[..cut].char_indices().next_back().map(|(i, _)| i).unwrap_or(0);
        s.replace_range(prev..cut, "");
    }
    let trimmed = s.trim_end_matches(['.', ' ']).trim_start();
    if trimmed.is_empty() {
        return "_".into();
    }
    let stem = trimmed.split('.').next().unwrap().to_ascii_uppercase();
    let base = stem.trim_end_matches(|c: char| c.is_ascii_digit());
    let reserved = RESERVED.contains(&stem.as_str())
        || (matches!(base, "COM" | "LPT") && stem.len() == base.len() + 1);
    if reserved { format!("_{trimmed}") } else { trimmed.to_string() }
}

pub(crate) fn partial_dir(downloads: &Path) -> PathBuf {
    downloads.join(".nexo-partial")
}

/// Mismo emisor, ruta, tamaño y fecha ⇒ mismo parcial ⇒ se puede reanudar.
pub(crate) fn partial_path(downloads: &Path, peer: DeviceId, f: &OfferedFile) -> PathBuf {
    let mut h = blake3::Hasher::new();
    h.update(peer.as_bytes()).update(f.path.as_bytes());
    h.update(&f.size.to_be_bytes()).update(&f.modified.to_be_bytes());
    partial_dir(downloads).join(format!("{}.nexo-part", &h.finalize().to_hex()[..32]))
}

fn numbered(name: &str, n: u32) -> String {
    if n == 1 {
        return name.into();
    }
    match name.rfind('.').filter(|&i| i > 0) {
        Some(i) => format!("{} ({n}){}", &name[..i], &name[i..]),
        None => format!("{name} ({n})"),
    }
}

/// Crea una carpeta nueva; si ya existe usa «Fotos (2)», «Fotos (3)»…
pub(crate) fn unique_dir(parent: &Path, name: &str) -> Result<PathBuf> {
    for n in 1..10_000 {
        let dir = parent.join(if n == 1 { name.into() } else { format!("{name} ({n})") });
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Err(Error::Protocol("demasiadas carpetas con el mismo nombre".into()))
}

/// Mueve el archivo terminado a su sitio sin pisar nunca uno existente.
pub(crate) fn place(tmp: &Path, dir: &Path, name: &str) -> Result<PathBuf> {
    static PLACING: Mutex<()> = Mutex::new(());
    let _guard = PLACING.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(dir)?;
    for n in 1..10_000 {
        let dest = dir.join(numbered(name, n));
        if std::fs::symlink_metadata(&dest).is_err() {
            std::fs::rename(tmp, &dest)?;
            return Ok(dest);
        }
    }
    Err(Error::Protocol("demasiados archivos con el mismo nombre".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(s: &str) -> String {
        sanitize(s).unwrap().join("/")
    }

    #[test]
    fn hostile_names_stay_inside_the_folder() {
        assert_eq!(clean("../../etc/passwd"), "etc/passwd");
        assert_eq!(clean(r"..\..\Windows\win.ini"), "Windows/win.ini");
        assert_eq!(clean("/abs/x"), "abs/x");
        assert_eq!(clean("C:/x"), "C_/x");
        assert_eq!(clean("nul.txt"), "_nul.txt");
        assert_eq!(clean("COM1"), "_COM1");
        assert_eq!(clean("comida.txt"), "comida.txt");
        assert_eq!(clean("foto.jpg. . "), "foto.jpg");
        assert_eq!(clean("a\u{202e}fdp.exe"), "afdp.exe");
        assert_eq!(clean("..."), "_");
        assert!(sanitize("../..").is_err());
        let long = clean(&format!("{}.jpeg", "ñ".repeat(400)));
        assert!(long.len() <= 200 && long.ends_with(".jpeg"));
    }

    #[test]
    fn placing_never_overwrites() {
        let d = tempfile::tempdir().unwrap();
        for want in ["a.txt", "a (2).txt", "a (3).txt"] {
            let tmp = d.path().join("tmp");
            std::fs::write(&tmp, want).unwrap();
            let got = place(&tmp, d.path(), "a.txt").unwrap();
            assert_eq!(got.file_name().unwrap(), want);
        }
    }
}
