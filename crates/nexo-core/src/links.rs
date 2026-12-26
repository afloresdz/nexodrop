//! Las conexiones con cada equipo: a dónde llamar, cuándo insistir y con cuál quedarse.
//!
//! La red local va siempre primero. Fuera de ella se usa el túnel que haya y, en cuanto vuelve a haber red local, se pasa
//! a ella sin cortar lo que esté en marcha: la conexión vieja se cierra cuando deja de usarse.

use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

use quinn::{Connection, VarInt};

use crate::{
    engine::{Nexo, State, now_ms},
    error::{Error, Result},
    identity::DeviceId,
    network::{self, Path, Spot, Via},
    protocol::Form,
    transport::peer_id,
};

/// Hay otra mejor.
const REPLACED: VarInt = VarInt::from_u32(4);
/// Sin tráfico durante más de lo que puede durar cualquier pregunta a una persona.
const UNUSED: Duration = Duration::from_millis(if cfg!(test) { 1500 } else { 100_000 });

pub(crate) struct Link {
    pub conn: Connection,
    /// `None`: ha dejado de haber camino, aunque todavía no se haya cortado.
    pub via: Option<Via>,
    /// Para saber si se usa: tramas con datos y desde cuándo no cambian.
    frames: u64,
    since: Instant,
}

impl Link {
    pub fn new(conn: Connection, via: Via) -> Self {
        Self { conn, via: Some(via), frames: 0, since: Instant::now() }
    }

    pub fn alive(&self) -> bool {
        self.conn.close_reason().is_none()
    }

    fn count(&self) -> u64 {
        let stats = self.conn.stats();
        stats.frame_tx.stream + stats.frame_rx.stream
    }
}

/// Cuándo volver a llamar a quien no contesta.
pub(crate) struct Wait {
    pub until: Instant,
    pub tries: u32,
}

impl State {
    /// La más nueva que tenga camino. Quien vuelve por otro lado es porque el anterior ya no le sirve.
    fn best(&self, id: DeviceId) -> Option<&Link> {
        let alive = || self.links.get(&id).into_iter().flatten().rev().filter(|l| l.alive());
        alive().find(|l| l.via.is_some()).or_else(|| alive().next())
    }

    pub fn link(&self, id: DeviceId) -> Option<Connection> {
        self.best(id).map(|l| l.conn.clone())
    }

    /// Por dónde se habla con ese equipo, si se puede.
    pub fn via(&self, id: DeviceId) -> Option<Via> {
        self.best(id)?.via
    }

    /// Está en la misma red. Los cascos y las copias pesadas no salen de ella.
    pub fn close_by(&self, id: DeviceId) -> bool {
        self.via(id) == Some(Via::Lan)
    }

    pub fn linked(&self) -> impl Iterator<Item = (DeviceId, Connection)> + '_ {
        self.links.keys().filter_map(|&id| Some((id, self.link(id)?)))
    }

    /// Todas las abiertas con ese equipo, también las que están de retirada.
    pub fn open_links(&self, id: DeviceId) -> Vec<Connection> {
        self.links.get(&id).into_iter().flatten().filter(|l| l.alive()).map(|l| l.conn.clone()).collect()
    }

    /// Todas las direcciones que se conocen de un equipo, sirvan ahora o no.
    fn known(&self, id: DeviceId) -> Vec<Spot> {
        let at = |tunnel| move |addr| Spot { addr, tunnel };
        let mut out: Vec<Spot> = self.nearby.get(&id).into_iter().flat_map(|n| &n.info.addrs).copied().map(at(false)).collect();
        if let Some(t) = self.trusted(id) {
            out.extend(t.last_addr.map(at(false)));
            out.extend(t.far_addr.map(at(true)));
            out.extend(&t.spots);
        }
        out
    }
}

impl Nexo {
    /// La red puede haber cambiado, o la persona acaba de abrir la app: se mira ya y se llama a todos otra vez.
    pub fn network_changed(&self) {
        self.spawn(|n| async move { n.refresh_network(true).await });
    }

    pub(crate) async fn refresh_network(&self, retry: bool) {
        let links: Vec<_> = {
            let s = self.state();
            s.links.values().flatten().filter(|l| l.alive()).map(|l| (l.conn.clone(), l.via)).collect()
        };
        let net = self.0.network.clone();
        let read = tokio::task::spawn_blocking(move || {
            let list = net.interfaces();
            let vias: Vec<_> = links
                .into_iter()
                .map(|(c, was)| (c.stable_id(), network::still(&*net, &list, c.remote_address(), c.local_ip(), was)))
                .collect();
            let hidden = !vias.iter().any(|(_, v)| *v == Some(Via::Lan)) && network::lan_hidden(&*net, &list);
            (list, vias, hidden)
        });
        let Ok((list, vias, hidden)) = read.await else { return };
        let (retry, told, redraw) = {
            let mut s = self.state();
            let retry = retry || s.interfaces != list;
            s.interfaces = list;
            let spots = network::own_spots(&s.interfaces, self.port());
            let told = s.spots != spots;
            if told {
                s.spots = spots;
                s.spots_at = now_ms().max(s.spots_at.saturating_add(1));
            }
            let mut redraw = std::mem::replace(&mut s.lan_hidden, hidden) != hidden;
            for l in s.links.values_mut().flatten() {
                if let Some((_, via)) = vias.iter().find(|(id, _)| *id == l.conn.stable_id()) {
                    redraw |= std::mem::replace(&mut l.via, *via) != *via;
                }
            }
            if retry {
                s.dialing.clear();
                s.shut.clear();
            }
            (retry, told, redraw)
        };
        if told {
            self.spread_family(None);
        }
        if redraw {
            self.touch();
        }
        if retry {
            self.reconnect();
        }
    }

    /// Mantiene un enlace con cada dispositivo de confianza, y busca la red local si va por otro lado. Marca primero el
    /// de menor identificador; el otro espera unos segundos por si el primero no puede.
    pub(crate) fn reconnect(&self) {
        let (list, due) = {
            let mut s = self.state();
            let now = Instant::now();
            let ids: Vec<DeviceId> = s.settings.trusted.keys().copied().collect();
            let mut due = Vec::new();
            for id in ids {
                let seen = s.nearby.get(&id).map(|n| now - n.since);
                let patient = self.id() > id && seen.is_some_and(|t| t < Duration::from_secs(5));
                let ready = s.dialing.get(&id).is_none_or(|w| w.until <= now);
                if patient || !ready || s.close_by(id) {
                    continue;
                }
                let tries = s.dialing.get(&id).map_or(0, |w| w.tries);
                s.dialing.insert(id, Wait { until: now + Duration::from_secs(20), tries });
                due.push((id, s.known(id), seen.is_some(), s.via(id).is_some(), tries));
            }
            (s.interfaces.clone(), due)
        };
        for (id, known, seen, linked, tries) in due {
            let mut paths = network::paths(&*self.0.network, &list, &known, self.port());
            if linked {
                paths.retain(|p| p.via == Via::Lan);
            }
            // Sin ningún camino no se envía nada: se vuelve a mirar cuando cambie la red.
            if paths.is_empty() {
                continue;
            }
            let near = seen || paths.iter().any(|p| p.near);
            let secs = self.patience(linked, seen, near, tries);
            self.state().dialing.insert(id, Wait { until: Instant::now() + Duration::from_secs(secs), tries: tries + 1 });
            self.spawn(|n| async move {
                if let Err(e) = n.call(id, &paths).await {
                    tracing::debug!("{id:?}: {e}");
                }
            });
        }
    }

    /// Segundos hasta el siguiente intento. Quien vuelve llama él mismo al llegar, así que insistir cada vez menos no
    /// retrasa casi nada y ahorra batería.
    fn patience(&self, linked: bool, seen: bool, near: bool, tries: u32) -> u64 {
        let phone = matches!(self.0.host.form, Form::Phone | Form::Tablet);
        let grow = |first: u64, most: u64| (first << tries.min(8)).min(most);
        match (linked, seen) {
            (true, _) if near => grow(15, 300),
            (true, _) => grow(60, 900),
            (false, true) => 9,
            (false, false) => grow(20, if phone { 180 } else { 60 }),
        }
    }

    pub(crate) async fn connect(&self, id: DeviceId) -> Result<Connection> {
        let (list, known, old) = {
            let s = self.state();
            let old = s.link(id);
            if let (Some(conn), Some(_)) = (&old, s.via(id)) {
                return Ok(conn.clone());
            }
            (s.interfaces.clone(), s.known(id), old)
        };
        let paths = network::paths(&*self.0.network, &list, &known, self.port());
        match (self.call(id, &paths).await, old) {
            (Err(_), Some(old)) if old.close_reason().is_none() => Ok(old),
            (res, _) => res,
        }
    }

    async fn call(&self, id: DeviceId, paths: &[Path]) -> Result<Connection> {
        if paths.is_empty() {
            return Err(Error::Unreachable);
        }
        let conn = self.0.transport.dial(paths, Some(id)).await?;
        let via = self.via_of(&conn);
        // Mientras se marcaba puede haber llegado el otro por la red local.
        let better = {
            let s = self.state();
            if via != Via::Lan && s.close_by(id) { s.link(id) } else { None }
        };
        if let Some(better) = better {
            conn.close(REPLACED, b"replaced");
            return Ok(better);
        }
        self.adopt(conn.clone())?;
        Ok(conn)
    }

    /// Conecta por dirección, para redes que bloquean mDNS.
    pub async fn connect_address(&self, addr: SocketAddr) -> Result<DeviceId> {
        let list = self.state().interfaces.clone();
        let via = network::via(&*self.0.network, &list, addr, None).unwrap_or(Via::Lan);
        let conn = self.0.transport.dial(&[Path { addr, via, near: false }], None).await?;
        let id = peer_id(&conn)?;
        if id == self.id() {
            return Err(Error::UnknownDevice);
        }
        self.adopt(conn)?;
        Ok(id)
    }

    /// Se leen otra vez las interfaces: la conexión puede ser justo lo primero que pasa tras cambiar de red.
    pub(crate) fn via_of(&self, conn: &Connection) -> Via {
        let net = &*self.0.network;
        network::via(net, &net.interfaces(), conn.remote_address(), conn.local_ip()).unwrap_or(Via::Internet)
    }

    /// Cierra las que han quedado de sobra, cuando ya no se usan: la del túnel al volver a casa, o las repetidas si se han
    /// llamado los dos a la vez. Lo hace solo uno de los dos, para que no cierre cada uno la que se queda el otro.
    pub(crate) fn retire(&self) {
        let me = self.id();
        let mut s = self.state();
        let now = Instant::now();
        let mut busy: Vec<DeviceId> = s.transfers.iter().filter(|t| !t.state.finished()).map(|t| t.peer).collect();
        busy.extend(s.prompts.iter().map(|(p, _)| p.device));
        let kept: Vec<_> = s.links.keys().filter(|id| me < **id).filter_map(|id| Some((*id, s.link(*id)?.stable_id()))).collect();
        for (id, keep) in kept {
            for l in s.links.get_mut(&id).into_iter().flatten().filter(|l| l.alive() && l.conn.stable_id() != keep) {
                let frames = l.count();
                if frames != l.frames || busy.contains(&id) {
                    (l.frames, l.since) = (frames, now);
                } else if now - l.since > UNUSED {
                    l.conn.close(REPLACED, b"replaced");
                }
            }
        }
    }

    /// La conexión entrante sale del mismo socket en el que escucha el otro extremo,
    /// así que su dirección sirve para volver a llamar.
    pub(crate) fn remember_address(&self, id: DeviceId, conn: &Connection) {
        let mut addr = conn.remote_address();
        addr.set_ip(addr.ip().to_canonical());
        let changed = {
            let mut s = self.state();
            let via = s.links.get(&id).into_iter().flatten().find(|l| l.conn.stable_id() == conn.stable_id()).and_then(|l| l.via);
            match (s.settings.trusted.get_mut(&id), via) {
                (Some(t), Some(via)) => {
                    let slot = if via == Via::Lan { &mut t.last_addr } else { &mut t.far_addr };
                    slot.replace(addr) != Some(addr)
                }
                _ => false,
            }
        };
        if changed {
            self.save();
        }
    }
}
