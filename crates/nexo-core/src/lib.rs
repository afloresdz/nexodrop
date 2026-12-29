//! Motor de NexoDrop. No sabe nada de interfaces ni de APIs de un sistema concreto:
//! recibe un [`Host`] con el portapapeles y los cascos del equipo y expone un estado
//! ([`Snapshot`]) y unas órdenes ([`Nexo`]).

mod audio;
mod catalog;
mod clipboard;
mod congestion;
mod discovery;
mod engine;
mod error;
mod family;
mod fast;
mod files;
mod headset;
mod identity;
mod links;
mod network;
mod pairing;
mod protocol;
mod snapshot;
mod store;
mod transfer;
mod transport;
pub mod update;

#[cfg(test)]
mod tests;

pub use audio::{AudioRouter, Headset, normalize_address};
pub use clipboard::{ClipContent, ClipRead, Clipboard};
pub use engine::{Event, Host, Nexo, Options, is_web_url};
pub use error::{Error, Result};
pub use files::Shared;
pub use identity::DeviceId;
pub use network::{Interface, Kind, Network, Via};
pub use protocol::{Form, Platform};
pub use snapshot::*;
pub use store::{DevicePrefs, Visibility};
