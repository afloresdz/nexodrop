//! Emparejado por código de seis cifras.
//!
//! El código se deriva de las dos claves públicas que ha visto cada extremo y de dos
//! números aleatorios. Quien inicia se compromete con el suyo antes de ver el otro, así
//! que un intermediario no puede probar combinaciones: tiene un intento y una
//! probabilidad entre un millón.

use crate::identity::DeviceId;

pub(crate) fn nonce() -> [u8; 32] {
    let mut n = [0; 32];
    getrandom::fill(&mut n).expect("generador aleatorio del sistema");
    n
}

pub(crate) fn random_u64() -> u64 {
    // 53 bits: los identificadores llegan intactos a JavaScript.
    u64::from_be_bytes(nonce()[..8].try_into().unwrap()) >> 11
}

pub(crate) fn commit(nonce: &[u8; 32]) -> [u8; 32] {
    blake3::derive_key("nexo 2026 pairing commit v1", nonce)
}

pub(crate) fn code(initiator: DeviceId, responder: DeviceId, ni: &[u8; 32], nr: &[u8; 32]) -> String {
    let mut h = blake3::Hasher::new_derive_key("nexo 2026 pairing code v1");
    for part in [initiator.as_bytes(), responder.as_bytes(), ni, nr] {
        h.update(part);
    }
    let n = u64::from_be_bytes(h.finalize().as_bytes()[..8].try_into().unwrap());
    format!("{:06}", n % 1_000_000)
}
