//! Traspaso de cascos: quien los quiere pide a quien los tiene que los suelte y
//! después los conecta. Si no lo consigue, los devuelve.

use std::{sync::Arc, time::Duration};

use crate::{
    audio::AudioRouter,
    catalog,
    engine::{Event, Nexo, State, expect_ok, request},
    error::{Error, Result},
    identity::DeviceId,
    protocol::Request,
    snapshot::HeadsetView,
};

const ATTEMPTS: u32 = 4;
const RETRY: Duration = Duration::from_millis(if cfg!(test) { 20 } else { 900 });

impl State {
    pub(crate) fn headset_views(&self, me: DeviceId) -> Vec<HeadsetView> {
        let mut out: Vec<HeadsetView> = Vec::new();
        let theirs = self
            .settings
            .trusted
            .iter()
            .filter(|(_, t)| t.prefs.headsets)
            .filter_map(|(id, _)| Some((*id, &self.status.get(id)?.headsets)));
        // Se ve en qué equipo están aunque esté lejos, pero desde allí no pueden cambiar.
        for (id, list) in std::iter::once((me, &self.headsets)).chain(theirs) {
            let reachable = id == me || self.close_by(id);
            for h in list {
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
                    out.len() - 1
                });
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
                let mut free = s.headsets.iter().filter(|h| !h.connected);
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
            Ok(Ok(list)) => list,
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
