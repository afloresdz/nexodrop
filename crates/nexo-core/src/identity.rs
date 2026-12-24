//! Identidad de un dispositivo: un par de claves Ed25519 y un certificado autofirmado.
//!
//! El identificador público es el BLAKE3 de la clave pública (SPKI), así que quien
//! anuncia un `DeviceId` tiene que demostrar en el handshake TLS que posee la clave
//! privada. No hay servidores ni cuentas.

use std::{fmt, path::Path, str::FromStr};

use rcgen::{CertificateParams, KeyPair, PKCS_ED25519};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::{Error, Result};

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeviceId([u8; 32]);

impl DeviceId {
    pub fn from_certificate(cert: &CertificateDer<'_>) -> Result<Self> {
        let parsed = webpki::EndEntityCert::try_from(cert)
            .map_err(|e| Error::Protocol(format!("certificado: {e}")))?;
        Ok(Self(*blake3::hash(parsed.subject_public_key_info().as_ref()).as_bytes()))
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn short(&self) -> String {
        hex::encode(&self.0[..4])
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&hex::encode(self.0))
    }
}

impl fmt::Debug for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DeviceId({})", self.short())
    }
}

impl FromStr for DeviceId {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        let mut out = [0; 32];
        hex::decode_to_slice(s, &mut out).map_err(|_| Error::UnknownDevice)?;
        Ok(Self(out))
    }
}

impl Serialize for DeviceId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for DeviceId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(serde::de::Error::custom)
    }
}

pub struct Identity {
    pub id: DeviceId,
    pub(crate) cert: CertificateDer<'static>,
    key: Vec<u8>,
}

impl Identity {
    /// Carga la identidad guardada o crea una nueva la primera vez.
    pub fn load_or_create(dir: &Path) -> Result<Self> {
        let path = dir.join("identity.key");
        let key = match std::fs::read(&path) {
            Ok(der) => der,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir_all(dir)?;
                let der = KeyPair::generate_for(&PKCS_ED25519)
                    .map_err(|e| Error::Protocol(e.to_string()))?
                    .serialize_der();
                write_private(&path, &der)?;
                der
            }
            Err(e) => return Err(e.into()),
        };
        Self::from_pkcs8(key)
    }

    fn from_pkcs8(key: Vec<u8>) -> Result<Self> {
        let bad = |e: rcgen::Error| Error::Protocol(format!("clave de identidad: {e}"));
        let pair = KeyPair::from_pkcs8_der_and_sign_algo(
            &PrivatePkcs8KeyDer::from(key.as_slice()),
            &PKCS_ED25519,
        )
        .map_err(bad)?;
        let cert = CertificateParams::new(vec!["nexo.local".into()])
            .and_then(|p| p.self_signed(&pair))
            .map_err(bad)?
            .der()
            .clone();
        Ok(Self { id: DeviceId::from_certificate(&cert)?, cert, key })
    }

    pub(crate) fn private_key(&self) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(self.key.clone()).into()
    }
}

/// Escribe de forma atómica un archivo que solo puede leer el usuario.
pub(crate) fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    let mut f = opts.open(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_survives_restart_and_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let a = Identity::load_or_create(dir.path()).unwrap();
        let b = Identity::load_or_create(dir.path()).unwrap();
        assert_eq!(a.id, b.id);
        assert_eq!(a.id, a.id.to_string().parse().unwrap());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.path().join("identity.key")).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }
}
