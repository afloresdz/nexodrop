//! Traspaso de cascos: quien los quiere pide a quien los tiene que los suelte y
//! después los conecta. Si no lo consigue, los devuelve.
//!
//! Solo se ven los que sirven para eso: los que la persona comparte y pueden estar en más de un equipo.

use std::{collections::BTreeMap, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{
    audio::{self, AudioRouter, Headset},
    catalog,
    engine::{Event, Nexo, State, clean_name, expect_ok, now_ms, request},
    error::{Error, Result},
    identity::DeviceId,
    protocol::Request,
    snapshot::{HeadsetView, MyHeadset},
};

const ATTEMPTS: u32 = 4;
const RETRY: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 900 });

/// Si unos cascos se comparten y cuándo lo dijo la persona. Vale en todos sus equipos: gana lo último que dijera.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub shared: bool,
    /// Para poder volver atrás también donde no están emparejados.
    #[serde(default)]
    pub name: String,
    pub at: u64,
}

/// Nadie tiene tantos cascos.
const MAX_CHOICES: usize = 64;

/// Lo que ha elegido la persona, por dirección. Lo que no está aquí se comparte.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Choices(BTreeMap<String, Choice>);

impl Choices {
    pub(crate) fn shared(&self, address: &str) -> bool {
        self.0.get(address).is_none_or(|c| c.shared)
    }

    pub(crate) fn set(&mut self, address: &str, name: String, shared: bool, now: u64) {
        let at = self.0.values().map(|c| c.at.saturating_add(1)).fold(now, u64::max);
        self.0.insert(address.to_owned(), Choice { shared, name, at });
    }

    /// Junta lo que cuenta otro equipo de la misma persona. Dice si había algo nuevo.
    pub(crate) fn merge(&mut self, theirs: Choices) -> bool {
        let mut any = false;
        for (address, mut c) in theirs.0 {
            c.name = clean_name(&c.name);
            let newer = match self.0.get(&address) {
                // A la vez, gana no compartir.
                Some(mine) => (c.at, !c.shared) > (mine.at, !mine.shared),
                None => self.0.len() < MAX_CHOICES && audio::normalize_address(&address).as_ref() == Some(&address),
            };
            if newer {
                self.0.insert(address, c);
                any = true;
            }
        }
        any
    }
}

impl State {
    /// Los de este equipo que se cuentan a otro.
    pub(crate) fn headsets_for(&self, id: DeviceId) -> Vec<Headset> {
        let turns = self.trusted(id).is_some_and(|t| t.prefs.headsets);
        self.headsets.iter().filter(|h| turns && self.settings.headset_choices.shared(&h.address)).cloned().collect()
    }

    /// Los de este equipo y los que no se comparten en ninguno.
    pub(crate) fn my_headsets(&self) -> Vec<MyHeadset> {
        let choices = &self.settings.headset_choices;
        let mine = |address: &str| self.headsets.iter().any(|h| h.address == address);
        let here = self.headsets.iter().map(|h| (&h.address, &h.name, choices.shared(&h.address)));
        let hidden = choices.0.iter().filter(|(a, c)| !c.shared && !mine(a)).map(|(a, c)| (a, &c.name, false));
        here.chain(hidden).map(|(address, name, shared)| MyHeadset { address: address.clone(), name: name.clone(), shared }).collect()
    }

    pub(crate) fn headset_views(&self, me: DeviceId) -> Vec<HeadsetView> {
        // Sin nadie con quien turnarse los cascos, no pintan nada aquí.
        if !self.settings.trusted.values().any(|t| t.prefs.headsets) {
            return Vec::new();
        }
        let mut out: Vec<HeadsetView> = Vec::new();
        let mut places: Vec<u32> = Vec::new();
        let theirs = self
            .settings
            .trusted
            .iter()
            .filter(|(_, t)| t.prefs.headsets)
            .filter_map(|(id, _)| Some((*id, &self.status.get(id)?.headsets)));
        // Se ve en qué equipo están aunque esté lejos, pero desde allí no pueden cambiar.
        for (id, list) in std::iter::once((me, &self.headsets)).chain(theirs) {
            let reachable = id == me || self.close_by(id);
            for h in list.iter().filter(|h| self.settings.headset_choices.shared(&h.address)) {
                let i = out.iter().position(|v| v.address == h.address).unwrap_or_else(|| {
                    let chosen = self.settings.headset_looks.get(&h.address);
                    out.push(HeadsetView {
                        address: h.address.clone(),
                        name: h.name.clone(),
                        custom_look: chosen.is_some(),
                        look: chosen.cloned().unwrap_or_else(|| catalog::headset(&h.name).into()),
                        battery: None,
                        on: None,
                        known: Vec::new(),
                        moving: self.moving.as_ref() == Some(&h.address),
                    });
                    places.push(0);
                    out.len() - 1
                });
                places[i] += 1;
                let v = &mut out[i];
                if reachable {
                    v.known.push(id);
                }
                v.battery = v.battery.or(h.battery);
                if h.connected && v.on.is_none() {
                    v.on = Some(id);
                }
            }
        }
        // Los que solo conoce un equipo no se pueden turnar: ahí se ven mientras suenan, y en los demás no se ven.
        let mut places = places.into_iter();
        out.retain(|v| places.next() > Some(1) || v.on == Some(me));
        out
    }

    fn holders(&self, address: &str) -> Vec<DeviceId> {
        let on = |id: &DeviceId| {
            self.status.get(id).is_some_and(|s| s.headsets.iter().any(|h| h.connected && h.address == address))
        };
        self.settings.trusted.iter().filter(|(id, t)| t.prefs.headsets && on(id)).map(|(id, _)| *id).collect()
    }
}

impl Nexo {
    /// Compartir o no unos cascos, en todos los equipos de la persona. Los que no se comparten no se ven ni se mueven.
    pub fn share_headset(&self, address: &str, shared: bool) {
        {
            let mut s = self.state();
            let known = s.headsets.iter().chain(s.status.values().flat_map(|t| &t.headsets));
            let name = known.into_iter().find(|h| h.address == address).map(|h| h.name.clone());
            let name = name.or_else(|| s.settings.headset_choices.0.get(address).map(|c| c.name.clone())).unwrap_or_default();
            s.settings.headset_choices.set(address, name, shared, now_ms());
        }
        self.save();
        self.broadcast_status();
    }

    /// Trae los cascos a este equipo.
    pub async fn take_headset(&self, address: &str) -> Result<()> {
        self.claim(address, false).await
    }

    /// Lleva los cascos a otro equipo (o a este).
    pub async fn move_headset(&self, address: &str, to: DeviceId) -> Result<()> {
        if to == self.id() {
            return self.take_headset(address).await;
        }
        let conn = self.trusted_link(to)?;
        self.within_reach(to)?;
        expect_ok(request(&conn, &Request::TakeHeadset { address: address.into() }).await?)
    }

    fn within_reach(&self, id: DeviceId) -> Result<()> {
        let s = self.state();
        if s.close_by(id) { Ok(()) } else { Err(Error::TooFar(s.name_of(id))) }
    }

    async fn claim(&self, address: &str, auto: bool) -> Result<()> {
        let audio = self.0.host.audio.clone().ok_or_else(|| Error::Audio("no disponible en este equipo".into()))?;
        let (name, holders) = {
            let mut s = self.state();
            let mine = s.headsets.iter().find(|h| h.address == address);
            let mine = mine.ok_or_else(|| Error::Audio("empareja antes los cascos con este equipo".into()))?;
            if !s.settings.headset_choices.shared(address) {
                return Err(Error::HeadsetBusy("no se comparten".into()));
            }
            if mine.connected {
                return Ok(());
            }
            let name = mine.name.clone();
            if s.moving.is_some() {
                return Err(Error::HeadsetBusy("ya se están moviendo".into()));
            }
            let holders = s.holders(address);
            if let Some(far) = holders.iter().find(|id| !s.close_by(**id)) {
                return Err(Error::TooFar(s.name_of(*far)));
            }
            s.moving = Some(address.into());
            (name, holders)
        };
        self.touch();
        let res = self.handover(&audio, address, auto, &holders).await;
        self.refresh_headsets(&audio).await;
        self.state().moving = None;
        self.touch();
        if res.is_ok() {
            self.emit(Event::HeadsetArrived { name });
        }
        res
    }

    async fn handover(
        &self, audio: &Arc<dyn AudioRouter>, address: &str, auto: bool, holders: &[DeviceId],
    ) -> Result<()> {
        for &id in holders {
            // Si el otro equipo ha desaparecido, los cascos ya están libres.
            let Ok(conn) = self.trusted_link(id) else { continue };
            match request(&conn, &Request::ReleaseHeadset { address: address.into(), auto }).await {
                Ok(reply) => expect_ok(reply)?,
                Err(Error::Net(_) | Error::Lost | Error::Timeout) => {}
                Err(e) => return Err(e),
            }
        }
        // Tras soltarlos, muchos cascos tardan un instante en volver a ser conectables.
        let mut last = Error::Audio("no responden".into());
        for attempt in 0..ATTEMPTS {
            if attempt > 0 {
                tokio::time::sleep(RETRY * attempt).await;
            }
            match self.blocking(audio, address, |a, addr| a.connect(addr)).await {
                Ok(()) => return Ok(()),
                Err(e) => last = e,
            }
        }
        if let Some(conn) = holders.first().and_then(|id| self.trusted_link(*id).ok()) {
            let _ = request(&conn, &Request::TakeHeadset { address: address.into() }).await;
        }
        Err(last)
    }

    pub(crate) async fn release_headset(&self, to: DeviceId, address: &str, auto: bool) -> Result<()> {
        let audio = self.0.host.audio.clone().ok_or_else(|| Error::Audio("no disponible".into()))?;
        let name = {
            let s = self.state();
            if !s.settings.headset_choices.shared(address) {
                return Err(Error::HeadsetBusy("no se comparten".into()));
            }
            match s.headsets.iter().find(|h| h.address == address) {
                Some(h) if h.connected => h.name.clone(),
                _ => return Ok(()),
            }
        };
        let probe = audio.clone();
        let (call, playing) = tokio::task::spawn_blocking(move || (probe.in_call(), probe.playing()))
            .await
            .map_err(|e| Error::Audio(e.to_string()))?;
        if call {
            return Err(Error::HeadsetBusy("hay una llamada en curso".into()));
        }
        if auto && playing {
            return Err(Error::HeadsetBusy("está sonando algo".into()));
        }
        self.blocking(&audio, address, |a, addr| a.disconnect(addr)).await?;
        self.refresh_headsets(&audio).await;
        let to = self.state().name_of(to);
        self.emit(Event::HeadsetLeft { name, to });
        Ok(())
    }

    /// Vigila los cascos y, si algo empieza a sonar aquí, los trae solo.
    pub(crate) async fn watch_audio(&self) {
        let audio = self.0.host.audio.clone().expect("comprobado");
        let mut tick = tokio::time::interval(Duration::from_millis(if cfg!(test) { 50 } else { 1000 }));
        let (mut n, mut sounding) = (0u32, 0u32);
        loop {
            tick.tick().await;
            if n.is_multiple_of(3) {
                self.refresh_headsets(&audio).await;
            }
            n = n.wrapping_add(1);
            if !self.state().settings.follow_audio {
                sounding = 0;
                continue;
            }
            let probe = audio.clone();
            let playing = tokio::task::spawn_blocking(move || probe.playing()).await.unwrap_or(false);
            sounding = if playing { sounding.saturating_add(1) } else { 0 };
            // Dos lecturas seguidas: un aviso breve del sistema no debe mover nada.
            if sounding != 2 {
                continue;
            }
            let target = {
                let s = self.state();
                let mut free = s.headsets.iter().filter(|h| !h.connected && s.settings.headset_choices.shared(&h.address));
                let any_here = s.headsets.iter().any(|h| h.connected);
                free.find(|h| !any_here && s.holders(&h.address).iter().any(|id| s.close_by(*id))).map(|h| h.address.clone())
            };
            if let Some(address) = target
                && let Err(e) = self.claim(&address, true).await {
                    tracing::info!("los cascos se quedan donde están: {e}");
                }
        }
    }

    async fn refresh_headsets(&self, audio: &Arc<dyn AudioRouter>) {
        let _turn = self.0.headset_reads.lock().await;
        let audio = audio.clone();
        let list = match tokio::task::spawn_blocking(move || audio.headsets()).await {
            Ok(Ok(list)) => audio::unify(list),
            Ok(Err(e)) => return tracing::debug!("cascos: {e}"),
            Err(_) => return,
        };
        let changed = {
            let mut s = self.state();
            let changed = s.headsets != list;
            s.headsets = list;
            changed
        };
        if changed {
            self.touch();
            self.broadcast_status();
        }
    }

    async fn blocking(
        &self, audio: &Arc<dyn AudioRouter>, address: &str,
        f: fn(&dyn AudioRouter, &str) -> std::io::Result<()>,
    ) -> Result<()> {
        let (audio, address) = (audio.clone(), address.to_owned());
        tokio::task::spawn_blocking(move || f(&*audio, &address))
            .await
            .map_err(|e| Error::Audio(e.to_string()))?
            .map_err(|e| Error::Audio(e.to_string()))
    }
}
