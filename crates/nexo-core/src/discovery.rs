//! Descubrimiento por mDNS/DNS-SD (`_nexo._udp.local`).

use std::{net::{IpAddr, SocketAddr}, str::FromStr};

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use serde::de::{DeserializeOwned, IntoDeserializer, value::StrDeserializer};

use crate::{
    error::Result,
    identity::DeviceId,
    protocol::{Form, Platform},
    store::Visibility,
};

const SERVICE: &str = "_nexo._udp.local.";

#[derive(Clone, Debug)]
pub(crate) struct Announcement {
    pub id: DeviceId,
    /// Solo se anuncia cuando el dispositivo es visible para todos.
    pub name: Option<String>,
    pub platform: Platform,
    pub form: Form,
    pub addrs: Vec<SocketAddr>,
}

pub(crate) enum Found {
    Up(Announcement),
    Down(String),
}

pub(crate) struct Discovery {
    daemon: ServiceDaemon,
    fullname: String,
}

impl Discovery {
    pub fn start(id: DeviceId, on_event: impl Fn(Found) + Send + 'static) -> Result<Self> {
        let daemon = ServiceDaemon::new()?;
        let events = daemon.browse(SERVICE)?;
        std::thread::Builder::new().name("nexo-mdns".into()).spawn(move || {
            while let Ok(event) = events.recv() {
                match event {
                    ServiceEvent::ServiceResolved(s) => {
                        let prop = |k| s.get_property_val_str(k);
                        let Some(peer) = prop("id").and_then(|v| DeviceId::from_str(v).ok()) else { continue };
                        if peer == id {
                            continue;
                        }
                        let addrs = s.get_addresses().iter().map(|a| a.to_ip_addr()).filter(dialable);
                        on_event(Found::Up(Announcement {
                            id: peer,
                            name: prop("n").map(str::to_owned),
                            platform: parse(prop("p")),
                            form: parse(prop("f")),
                            addrs: { let mut v: Vec<_> = addrs.map(|ip| SocketAddr::new(ip, s.get_port())).collect(); v.sort(); v },
                        }));
                    }
                    ServiceEvent::ServiceRemoved(_, fullname) => {
                        let instance = fullname.split('.').next().unwrap_or_default();
                        on_event(Found::Down(instance.to_owned()));
                    }
                    _ => {}
                }
            }
        })?;
        Ok(Self { daemon, fullname: format!("{}.{SERVICE}", instance(id)) })
    }

    pub fn announce(&self, id: DeviceId, name: &str, form: Form, port: u16, visibility: Visibility) -> Result<()> {
        // Al dejar de ser visible hay que retirar el nombre de las cachés vecinas.
        let _ = self.daemon.unregister(&self.fullname).map(|r| r.recv_timeout(std::time::Duration::from_millis(500)));
        if visibility == Visibility::Hidden {
            return Ok(());
        }
        let mut props = vec![("id", id.to_string())];
        if visibility == Visibility::Everyone {
            let tag = |v| serde_json::to_value(v).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default();
            props.push(("n", name.chars().take(48).collect()));
            props.push(("p", tag(serde_json::json!(Platform::current()))));
            props.push(("f", tag(serde_json::json!(form))));
        }
        let info = ServiceInfo::new(
            SERVICE, &instance(id), &format!("nexo-{}.local.", id.short()), "", port, props.as_slice(),
        )?
        .enable_addr_auto();
        Ok(self.daemon.register(info)?)
    }

    pub fn shutdown(&self) {
        let _ = self.daemon.unregister(&self.fullname).map(|r| r.recv_timeout(std::time::Duration::from_millis(300)));
        let _ = self.daemon.shutdown();
    }
}

pub(crate) fn instance(id: DeviceId) -> String {
    id.to_string()[..16].to_owned()
}

fn parse<T: DeserializeOwned + Default>(v: Option<&str>) -> T {
    let de: StrDeserializer<'_, serde::de::value::Error> = v.unwrap_or_default().into_deserializer();
    T::deserialize(de).unwrap_or_default()
}

/// Las direcciones de enlace local IPv6 necesitan interfaz: se prescinde de ellas.
fn dialable(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => !ip.is_unspecified(),
        IpAddr::V6(ip) => !ip.is_unspecified() && !ip.is_unicast_link_local(),
    }
}
