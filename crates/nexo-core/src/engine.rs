use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, OnceLock, atomic::AtomicBool, mpsc as std_mpsc},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use quinn::{Connection, ConnectionError, RecvStream, SendStream, VarInt};
use tokio::sync::{broadcast, oneshot, watch};
use tokio_util::sync::CancellationToken;

use crate::{
    audio::{self, AudioRouter, Headset},
    catalog,
    clipboard::{ClipContent, ClipRead, Clipboard},
    discovery::{Announcement, Discovery, Found, instance},
    error::{Error, Result},
    family::{MAX_RELATIVES, Relative},
    files::partial_dir,
    identity::{DeviceId, Identity},
    links::{Link, Wait},
    network::{self, Interface, Network, Spot, Via},
    pairing,
    protocol::{
        Clip, Form, LIMIT_STRANGER, LIMIT_TRUSTED, PairMsg, Platform, Reply, Request, Status,
    },
    snapshot::*,
    store::{DevicePrefs, Settings, Trusted, Visibility},
    transfer::{Incoming, Transfer},
    transport::{Transport, peer_id, recv_msg, send_msg},
};

const REPLY_TIMEOUT: Duration = Duration::from_secs(20);
const PROMPT_TIMEOUT: Duration = Duration::from_secs(90);
const EVERYONE_FOR: Duration = Duration::from_secs(600);
const CLIP_POLL: Duration = Duration::from_millis(350);
const CLIP_HISTORY: usize = 24;
/// Imagen más grande que sale sola fuera de la red local.
const CLIP_FAR: usize = 1 << 20;
/// Margen en el que dos copias en equipos distintos cuentan como simultáneas.
const CLIP_RACE: Duration = Duration::from_secs(5);

/// Por qué se corta una conexión.
const NOT_VISIBLE: VarInt = VarInt::from_u32(1);
const UNPAIRED: VarInt = VarInt::from_u32(2);
/// Lo han quitado de la familia y quizá todavía no lo sabe.
const REMOVED: VarInt = VarInt::from_u32(3);

/// Lo que aporta cada sistema operativo.
#[derive(Clone, Default)]
pub struct Host {
    pub form: Form,
    /// Marca y modelo tal y como los da el sistema. De aquí no sale: solo sirve para elegir el dibujo.
    pub model: String,
    pub clipboard: Option<Arc<dyn Clipboard>>,
    pub audio: Option<Arc<dyn AudioRouter>>,
    pub battery: Option<Arc<Battery>>,
    /// Cómo se mira la red. Sin poner nada, la del sistema.
    pub network: Option<Arc<dyn Network>>,
}

/// Porcentaje y si está cargando.
pub type Battery = dyn Fn() -> Option<(u8, bool)> + Send + Sync;

pub struct Options {
    pub data_dir: PathBuf,
    pub name: String,
    pub downloads: PathBuf,
    /// 0 elige un puerto libre.
    pub port: u16,
    pub discovery: bool,
}

/// Sucesos puntuales para notificaciones del sistema.
#[derive(Clone, Debug)]
pub enum Event {
    Prompt(Prompt),
    FilesReceived { from: String, paths: Vec<PathBuf> },
    ClipReceived { from: String },
    HeadsetArrived { name: String },
    HeadsetLeft { name: String, to: String },
    OpenUrl { from: String, url: String },
    /// Otro equipo de la familia ha traído a uno nuevo.
    Joined { name: String, by: String },
    /// Desde otro equipo han quitado a este de la familia.
    Removed { by: String },
}

/// Lo que contesta la persona a una pregunta.
#[derive(Clone, Copy, Default)]
pub(crate) struct Answer {
    accept: bool,
    /// Al emparejar: el otro equipo también es suyo.
    mine: bool,
}

#[derive(Clone)]
pub struct Nexo(pub(crate) Arc<Inner>);

pub(crate) struct Inner {
    /// Las órdenes pueden llegar desde un hilo sin runtime, como el de la ventana.
    runtime: tokio::runtime::Handle,
    pub identity: Arc<Identity>,
    pub transport: Transport,
    pub host: Host,
    pub network: Arc<dyn Network>,
    /// Las lecturas de cascos van de una en una, para no guardar una vieja sobre otra nueva.
    pub headset_reads: tokio::sync::Mutex<()>,
    pub stop: CancellationToken,
    /// Hay un medidor de velocidad en marcha.
    pub metering: AtomicBool,
    data_dir: PathBuf,
    /// Se guarda de uno en uno: si no, una copia vieja podría pisar un emparejamiento recién hecho.
    saving: Mutex<()>,
    state: Mutex<State>,
    changed: watch::Sender<u64>,
    events: broadcast::Sender<Event>,
    discovery: OnceLock<Discovery>,
    clip_writes: OnceLock<std_mpsc::Sender<ClipContent>>,
}

pub(crate) struct State {
    pub settings: Settings,
    everyone_until: Option<Instant>,
    pub nearby: HashMap<DeviceId, Nearby>,
    pub links: HashMap<DeviceId, Vec<Link>>,
    pub status: HashMap<DeviceId, Status>,
    pub dialing: HashMap<DeviceId, Wait>,
    /// Las redes de este equipo y las direcciones que cuenta a los de la misma persona.
    pub interfaces: Vec<Interface>,
    pub spots: Vec<Spot>,
    pub spots_at: u64,
    /// Una VPN de este equipo no deja pasar la red local.
    pub lan_hidden: bool,
    pub prompts: Vec<(Prompt, Option<oneshot::Sender<Answer>>)>,
    clips: VecDeque<(Clip, u64)>,
    clock: u64,
    battery: Option<(u8, bool)>,
    pub headsets: Vec<Headset>,
    /// Número del último estado enviado.
    status_seq: u64,
    pub moving: Option<String>,
    pub transfers: Vec<Transfer>,
    pub incoming: HashMap<(DeviceId, u64), Arc<Incoming>>,
    /// Quién no dejó entrar por TCP, y cuándo.
    pub shut: HashMap<DeviceId, Instant>,
    /// Lo cuenta quien instala las versiones nuevas; si nadie se encarga, no hay nada.
    update: Option<(UpdateStage, Option<String>)>,
}

pub(crate) struct Nearby {
    pub info: Announcement,
    pub since: Instant,
}

impl State {
    pub fn trusted(&self, id: DeviceId) -> Option<&Trusted> {
        self.settings.trusted.get(&id)
    }

    pub fn visibility(&self) -> Visibility {
        match self.everyone_until {
            Some(t) if t > Instant::now() => Visibility::Everyone,
            _ => self.settings.visibility,
        }
    }

    pub fn trusted_links(&self) -> Vec<(DeviceId, Connection)> {
        self.linked().filter(|(id, _)| self.settings.trusted.contains_key(id)).collect()
    }

    pub fn name_of(&self, id: DeviceId) -> String {
        let known = [
            self.status.get(&id).map(|s| &s.name),
            self.trusted(id).map(|t| &t.name),
            self.nearby.get(&id).and_then(|n| n.info.name.as_ref()),
        ];
        known.into_iter().flatten().find(|n| !n.is_empty()).cloned().unwrap_or_else(|| id.short())
    }

    fn look_of(&self, id: DeviceId) -> (Platform, Form) {
        if let Some(s) = self.status.get(&id) {
            (s.platform, s.form)
        } else if let Some(t) = self.trusted(id) {
            (t.platform, t.form)
        } else {
            self.nearby.get(&id).map(|n| (n.info.platform, n.info.form)).unwrap_or_default()
        }
    }

    /// Familia con la que se dibuja: la elegida aquí, la que dice tener o la genérica de su tipo.
    fn drawing_of(&self, id: DeviceId) -> (String, bool) {
        let trusted = self.trusted(id);
        if let Some(look) = trusted.and_then(|t| t.custom_look.clone()) {
            return (look, true);
        }
        let told = [self.status.get(&id).map(|s| &s.look), trusted.map(|t| &t.look)];
        let look = told.into_iter().flatten().find(|l| !l.is_empty()).cloned().unwrap_or_else(|| {
            let (platform, form) = self.look_of(id);
            catalog::device("", platform, form).into()
        });
        (look, false)
    }
}

impl Nexo {
    pub async fn start(options: Options, host: Host) -> Result<Self> {
        let identity = Arc::new(Identity::load_or_create(&options.data_dir)?);
        let settings = Settings::load(&options.data_dir, clean_name(&options.name), options.downloads)?;
        let transport = Transport::bind(identity.clone(), options.port)
            .or_else(|_| Transport::bind(identity.clone(), 0))?;
        let battery = host.battery.as_ref().and_then(|f| f());
        let network = host.network.clone().unwrap_or_else(|| Arc::new(network::System));
        let interfaces = network.interfaces();
        let spots = network::own_spots(&interfaces, transport.port());
        let nexo = Self(Arc::new(Inner {
            runtime: tokio::runtime::Handle::current(),
            identity,
            transport,
            host,
            network,
            headset_reads: Default::default(),
            stop: CancellationToken::new(),
            metering: AtomicBool::new(false),
            data_dir: options.data_dir,
            saving: Mutex::new(()),
            state: Mutex::new(State {
                settings,
                everyone_until: None,
                nearby: HashMap::new(),
                links: HashMap::new(),
                status: HashMap::new(),
                dialing: HashMap::new(),
                interfaces,
                spots,
                spots_at: now_ms(),
                lan_hidden: false,
                prompts: Vec::new(),
                clips: VecDeque::new(),
                clock: 0,
                battery,
                headsets: Vec::new(),
                status_seq: 0,
                moving: None,
                transfers: Vec::new(),
                shut: HashMap::new(),
                update: None,
                incoming: HashMap::new(),
            }),
            changed: watch::channel(0).0,
            events: broadcast::channel(64).0,
            discovery: OnceLock::new(),
            clip_writes: OnceLock::new(),
        }));
        nexo.save();

        if options.discovery {
            let (weak, rt) = (Arc::downgrade(&nexo.0), tokio::runtime::Handle::current());
            match Discovery::start(nexo.id(), move |found| {
                if let Some(inner) = weak.upgrade() {
                    let _guard = rt.enter();
                    Nexo(inner).on_found(found);
                }
            }) {
                Ok(d) => drop(nexo.0.discovery.set(d)),
                // Sin mDNS todavía se puede conectar por dirección.
                Err(e) => tracing::warn!("descubrimiento desactivado: {e}"),
            }
            nexo.announce();
        }
        nexo.spawn(|n| async move { n.accept_loop().await });
        nexo.spawn(|n| async move { n.maintain_loop().await });
        if nexo.0.host.clipboard.is_some() {
            nexo.watch_clipboard();
        }
        if nexo.0.host.audio.is_some() {
            nexo.spawn(|n| async move { n.watch_audio().await });
        }
        let downloads = nexo.state().settings.downloads.clone();
        tokio::task::spawn_blocking(move || sweep_partials(&downloads));
        Ok(nexo)
    }

    // ---- Consulta -------------------------------------------------------------

    pub fn id(&self) -> DeviceId {
        self.0.identity.id
    }

    pub fn port(&self) -> u16 {
        self.0.transport.port()
    }

    /// Avisa cada vez que cambia el estado.
    pub fn changes(&self) -> watch::Receiver<u64> {
        self.0.changed.subscribe()
    }

    pub fn events(&self) -> broadcast::Receiver<Event> {
        self.0.events.subscribe()
    }

    pub fn snapshot(&self) -> Snapshot {
        let s = self.state();
        let me = self.id();
        let mut ids: Vec<DeviceId> = s.settings.trusted.keys().copied().collect();
        if s.visibility() == Visibility::Everyone {
            ids.extend(s.nearby.values().filter(|n| n.info.name.is_some()).map(|n| n.info.id));
        }
        // Un desconocido con un envío o una pregunta en curso también se ve.
        ids.extend(s.transfers.iter().filter(|t| !t.state.finished()).map(|t| t.peer));
        ids.extend(s.prompts.iter().map(|(p, _)| p.device));
        let mut seen = std::collections::HashSet::new();
        ids.retain(|id| seen.insert(*id));

        let mut devices: Vec<Device> = ids
            .into_iter()
            .map(|id| {
                let (platform, form) = s.look_of(id);
                let (look, custom_look) = s.drawing_of(id);
                let status = s.status.get(&id);
                Device {
                    id,
                    name: s.name_of(id),
                    platform,
                    form,
                    look,
                    custom_look,
                    battery: status.and_then(|s| s.battery),
                    charging: status.is_some_and(|s| s.charging),
                    trusted: s.trusted(id).is_some(),
                    family: s.settings.family.has(id),
                    online: s.link(id).is_some() || (s.trusted(id).is_none() && s.nearby.contains_key(&id)),
                    via: s.via(id).filter(|v| *v != Via::Lan),
                    prefs: s.trusted(id).map(|t| t.prefs).unwrap_or_default(),
                }
            })
            .collect();
        devices.sort_by_key(|d| (!d.trusted, !d.online, d.name.to_lowercase(), d.id));

        Snapshot {
            me: Me {
                id: me,
                name: s.settings.name.clone(),
                platform: Platform::current(),
                form: self.0.host.form,
                look: self.my_look(&s),
                custom_look: s.settings.look.is_some(),
                battery: s.battery.map(|b| b.0),
                charging: s.battery.is_some_and(|b| b.1),
                visibility: s.visibility(),
                clipboard: s.settings.clipboard,
                follow_audio: s.settings.follow_audio,
                downloads: s.settings.downloads.clone(),
                port: self.port(),
                has_audio: self.0.host.audio.is_some(),
                headsets: s.my_headsets(),
                family: s.settings.family.others(me).next().is_some(),
                // Si aun así están todos conectados, no hay nada que arreglar.
                lan_hidden: s.lan_hidden && !s.settings.trusted.keys().any(|id| s.close_by(*id))
                    && (s.settings.trusted.is_empty() || s.settings.trusted.keys().any(|id| s.link(*id).is_none())),
                update: s.update.clone().map(|(stage, version)| UpdateView { auto: s.settings.auto_update, stage, version }),
            },
            devices,
            headsets: s.headset_views(me),
            transfers: s.transfers.iter().rev().map(|t| t.view(&s)).collect(),
            clips: s.clips.iter().map(|(clip, at)| clip_view(clip, *at)).collect(),
            prompts: s.prompts.iter().map(|(p, _)| p.clone()).collect(),
        }
    }

    // ---- Órdenes --------------------------------------------------------------

    pub fn set_name(&self, name: &str) {
        self.state().settings.name = clean_name(name);
        self.save();
        self.announce();
        self.broadcast_status();
    }

    pub fn set_visibility(&self, visibility: Visibility) {
        {
            let mut s = self.state();
            if visibility == Visibility::Everyone {
                s.everyone_until = Some(Instant::now() + EVERYONE_FOR);
            } else {
                s.everyone_until = None;
                s.settings.visibility = visibility;
                self.drop_strangers(&s);
            }
        }
        self.save();
        self.announce();
    }

    pub fn set_downloads(&self, dir: PathBuf) -> Result<()> {
        std::fs::create_dir_all(&dir)?;
        self.state().settings.downloads = dir;
        self.save();
        Ok(())
    }

    pub fn set_clipboard(&self, on: bool) {
        self.state().settings.clipboard = on;
        self.save();
    }

    pub fn set_follow_audio(&self, on: bool) {
        self.state().settings.follow_audio = on;
        self.save();
    }

    pub fn set_auto_update(&self, on: bool) {
        self.state().settings.auto_update = on;
        self.save();
    }

    /// Lo llama quien baja e instala las versiones nuevas, para que se vea por dónde va.
    pub fn set_update(&self, stage: UpdateStage, version: Option<String>) {
        self.state().update = Some((stage, version));
        self.touch();
    }

    /// Hay algo a medias que se perdería al cerrar.
    pub fn busy(&self) -> bool {
        let s = self.state();
        !s.prompts.is_empty() || s.moving.is_some() || s.transfers.iter().any(|t| !t.state.finished())
    }

    pub fn set_prefs(&self, id: DeviceId, prefs: DevicePrefs) -> Result<()> {
        self.state().settings.trusted.get_mut(&id).ok_or(Error::UnknownDevice)?.prefs = prefs;
        self.save();
        // Los cascos que se le cuentan dependen de esto.
        self.broadcast_status();
        Ok(())
    }

    /// Cambia el dibujo de un equipo; `None` vuelve al que se detecta. El del propio equipo se
    /// cuenta a los demás; el de otro solo cambia aquí.
    pub fn set_look(&self, id: DeviceId, look: Option<&str>) -> Result<()> {
        let look = look.map(catalog::clean).filter(|l| !l.is_empty());
        if id == self.id() {
            self.state().settings.look = look;
            self.save();
            self.broadcast_status();
        } else {
            self.state().settings.trusted.get_mut(&id).ok_or(Error::UnknownDevice)?.custom_look = look;
            self.save();
        }
        Ok(())
    }

    /// Cambia el dibujo de unos cascos en este equipo.
    pub fn set_headset_look(&self, address: &str, look: Option<&str>) {
        {
            let looks = &mut self.state().settings.headset_looks;
            match look.map(catalog::clean).filter(|l| !l.is_empty()) {
                Some(look) => drop(looks.insert(address.to_owned(), look)),
                None => drop(looks.remove(address)),
            }
        }
        self.save();
    }

    /// Empareja con un dispositivo cercano. Termina cuando ambas personas confirman.
    pub async fn pair(&self, id: DeviceId) -> Result<()> {
        let conn = self.connect(id).await?;
        self.pair_over(conn).await
    }

    pub async fn pair_with_address(&self, addr: SocketAddr) -> Result<DeviceId> {
        let id = self.connect_address(addr).await?;
        self.pair(id).await?;
        Ok(id)
    }

    /// Deja de confiar en un equipo. Si es de la familia, dejan de hacerlo todos; si es este mismo, se va de ella.
    pub async fn forget(&self, id: DeviceId) -> Result<()> {
        if self.state().settings.family.has(id) {
            self.remove_relative(id).await;
            return Ok(());
        }
        let link = self.state().link(id);
        if let Some(conn) = link {
            let _ = request(&conn, &Request::Unpair).await;
        }
        self.distrust(id);
        Ok(())
    }

    /// Responde a una petición pendiente (emparejado o archivos). `mine` solo cuenta al emparejar: el otro equipo es de
    /// la misma persona y, si allí dicen lo mismo, queda emparejado con todos los suyos.
    pub fn answer(&self, prompt: u64, accept: bool, mine: bool) {
        let mut s = self.state();
        if let Some((p, reply)) = s.prompts.iter_mut().find(|(p, _)| p.id == prompt) {
            if let Some(tx) = reply.take() {
                let _ = tx.send(Answer { accept, mine });
            }
            if let PromptKind::Pair { answered, .. } = &mut p.kind {
                *answered = accept;
            }
        }
        drop(s);
        self.touch();
    }

    pub async fn open_url(&self, id: DeviceId, url: &str) -> Result<()> {
        if !is_web_url(url) {
            return Err(Error::Protocol("solo se pueden abrir enlaces http o https".into()));
        }
        let conn = self.trusted_link(id)?;
        expect_ok(request(&conn, &Request::OpenUrl { url: url.into() }).await?)
    }

    /// Vuelve a copiar un elemento del historial, aquí y en los demás.
    pub fn copy_again(&self, clip: u64) {
        let content = self.state().clips.iter().find(|(c, _)| c.id == clip).map(|(c, _)| c.content.clone());
        if let Some(content) = content {
            if let Some(tx) = self.0.clip_writes.get() {
                let _ = tx.send(content.clone());
            }
            self.on_local_clip(content);
        }
    }

    /// Envía algo copiado aunque el sistema no deje vigilar el portapapeles, como en los móviles.
    /// Sin destino va a todos los que lo comparten. Devuelve a cuántos equipos ha salido.
    pub fn share_clip(&self, content: ClipContent, to: Option<DeviceId>) -> Result<usize> {
        if !content.within_limits() {
            return Err(Error::Protocol("está vacío o es demasiado grande".into()));
        }
        if !self.state().settings.clipboard {
            return Err(Error::Protocol("el portapapeles compartido está desactivado".into()));
        }
        Ok(self.spread_clip(content, to, true))
    }

    pub fn clip_image(&self, clip: u64) -> Option<Vec<u8>> {
        self.state().clips.iter().find(|(c, _)| c.id == clip).and_then(|(c, _)| match &c.content {
            ClipContent::Image { png, .. } => Some(png.clone()),
            _ => None,
        })
    }

    pub fn clear_clips(&self) {
        self.state().clips.clear();
        self.touch();
    }

    pub fn shutdown(&self) {
        self.0.stop.cancel();
        if let Some(d) = self.0.discovery.get() {
            d.shutdown();
        }
        self.0.transport.close();
    }

    // ---- Infraestructura ------------------------------------------------------

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.0.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn touch(&self) {
        self.0.changed.send_modify(|n| *n += 1);
    }

    pub(crate) fn emit(&self, event: Event) {
        let _ = self.0.events.send(event);
    }

    pub(crate) fn save(&self) {
        {
            let _turn = self.0.saving.lock().unwrap_or_else(|e| e.into_inner());
            let settings = self.state().settings.clone();
            settings.save(&self.0.data_dir);
        }
        self.touch();
    }

    pub(crate) fn spawn<F>(&self, task: impl FnOnce(Nexo) -> F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let stop = self.0.stop.clone();
        let task = task(self.clone());
        self.0.runtime.spawn(async move {
            tokio::select! { _ = stop.cancelled() => {}, _ = task => {} }
        });
    }

    fn announce(&self) {
        if self.0.discovery.get().is_none() {
            return;
        }
        let nexo = self.clone();
        self.0.runtime.spawn_blocking(move || {
            let (name, visibility) = {
                let s = nexo.state();
                (s.settings.name.clone(), s.visibility())
            };
            let d = nexo.0.discovery.get().expect("comprobado");
            if let Err(e) = d.announce(nexo.id(), &name, nexo.0.host.form, nexo.port(), visibility) {
                tracing::warn!("no se pudo anunciar: {e}");
            }
        });
    }

    pub(crate) fn on_found(&self, found: Found) {
        {
            let mut s = self.state();
            match found {
                Found::Up(info) => {
                    let known = s.nearby.get(&info.id);
                    let since = known.map_or_else(Instant::now, |n| n.since);
                    // Dirección nueva: no tiene sentido esperar por el fallo de la antigua.
                    if known.is_none_or(|n| n.info.addrs != info.addrs) {
                        s.dialing.remove(&info.id);
                    }
                    s.nearby.insert(info.id, Nearby { info, since });
                }
                Found::Down(name) => s.nearby.retain(|&id, _| instance(id) != name),
            }
        }
        self.touch();
        self.reconnect();
    }

    async fn maintain_loop(&self) {
        // El móvil avisa él mismo cuando cambia de red.
        let phone = matches!(self.0.host.form, Form::Phone | Form::Tablet);
        let look = if phone { 30 } else { 5 };
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        let mut seconds = 0u64;
        loop {
            tick.tick().await;
            seconds += 1;
            let expired = {
                let mut s = self.state();
                let expired = s.everyone_until.is_some_and(|t| t <= Instant::now());
                if expired {
                    s.everyone_until = None;
                    self.drop_strangers(&s);
                }
                expired
            };
            if expired {
                self.announce();
                self.touch();
            }
            if seconds.is_multiple_of(look) || seconds == 1 {
                self.refresh_network(false).await;
            }
            self.reconnect();
            self.retire();
            if seconds.is_multiple_of(60)
                && let Some(read) = self.0.host.battery.clone() {
                    let now = tokio::task::spawn_blocking(move || read()).await.ok().flatten();
                    if std::mem::replace(&mut self.state().battery, now) != now {
                        self.touch();
                        self.broadcast_status();
                    }
                }
        }
    }

    // ---- Conexiones -----------------------------------------------------------

    pub(crate) fn trusted_link(&self, id: DeviceId) -> Result<Connection> {
        let s = self.state();
        s.trusted(id).ok_or(Error::NotTrusted)?;
        s.link(id).ok_or(Error::Unreachable)
    }

    async fn accept_loop(&self) {
        while let Some(incoming) = self.0.transport.accept().await {
            let far = network::tunnel_end(&self.state().interfaces, incoming.local_ip());
            let Ok(incoming) = self.0.transport.welcome(incoming, far) else { continue };
            self.spawn(|n| async move {
                let Ok(Ok(conn)) = tokio::time::timeout(Duration::from_secs(5), incoming).await else { return };
                let Ok(id) = peer_id(&conn) else { return };
                let refuse = {
                    let s = n.state();
                    if id != n.id() && (s.trusted(id).is_some() || s.visibility() == Visibility::Everyone) {
                        None
                    } else if s.settings.family.removed(id) {
                        Some((REMOVED, "removed"))
                    } else {
                        Some((NOT_VISIBLE, "not visible"))
                    }
                };
                if let Some((code, why)) = refuse {
                    conn.close(code, why.as_bytes());
                } else if let Err(e) = n.adopt(conn) {
                    tracing::debug!("{id:?}: {e}");
                }
            });
        }
    }

    /// Registra una conexión ya autenticada y atiende lo que pida el otro extremo.
    pub(crate) fn adopt(&self, conn: Connection) -> Result<()> {
        let id = peer_id(&conn)?;
        let via = self.via_of(&conn);
        {
            let mut s = self.state();
            let links = s.links.entry(id).or_default();
            links.retain(Link::alive);
            links.push(Link::new(conn.clone(), via));
            // El otro puede haber reiniciado con el reloj cambiado: se vuelve a contar.
            if let Some(status) = s.status.get_mut(&id) {
                status.seq = 0;
            }
        }
        self.remember_address(id, &conn);
        self.touch();

        let hello = conn.clone();
        self.spawn(|n| async move {
            n.exchange_status(id, &hello).await;
            n.exchange_family(id, &hello).await;
        });
        let data = conn.clone();
        self.spawn(|n| async move {
            while let Ok(recv) = data.accept_uni().await {
                n.spawn(|n| async move { n.receive_file(id, recv).await });
            }
        });
        self.spawn(|n| async move {
            while let Ok((send, recv)) = conn.accept_bi().await {
                let conn = conn.clone();
                n.spawn(|n| async move {
                    if let Err(e) = n.handle(id, conn, send, recv).await {
                        tracing::debug!("petición de {id:?}: {e}");
                    }
                });
            }
            let end = conn.close_reason();
            tracing::debug!("{id:?}: fin de la conexión con {}: {end:?}", conn.remote_address());
            let refused = match end {
                Some(ConnectionError::ApplicationClosed(c)) => Some(c.error_code),
                _ => None,
            };
            if refused == Some(REMOVED) && n.state().settings.family.has(id) {
                n.leave_family(id);
            }
            n.on_disconnect(id, refused == Some(NOT_VISIBLE));
        });
        Ok(())
    }

    fn on_disconnect(&self, id: DeviceId, refused: bool) {
        {
            let mut s = self.state();
            if s.link(id).is_none() {
                s.links.remove(&id);
                // Quien no nos conoce no va a cambiar de idea enseguida: insistir solo gasta batería.
                if refused {
                    s.dialing.insert(id, Wait { until: Instant::now() + Duration::from_secs(20), tries: 0 });
                } else {
                    s.dialing.remove(&id);
                }
                if let Some(status) = s.status.get_mut(&id) {
                    status.headsets.clear();
                }
            }
        }
        self.touch();
    }

    fn drop_strangers(&self, s: &State) {
        // Lo que la persona ya tiene entre manos se deja terminar.
        let busy = |id| {
            s.prompts.iter().any(|(p, _)| p.device == id)
                || s.transfers.iter().any(|t| t.peer == id && !t.state.finished())
        };
        for (id, _) in s.linked() {
            if s.trusted(id).is_none() && !busy(id) {
                s.open_links(id).iter().for_each(|c| c.close(NOT_VISIBLE, b"not visible"));
            }
        }
    }

    pub(crate) fn my_status(&self) -> Status {
        let mut s = self.state();
        s.status_seq = now_ms().max(s.status_seq + 1);
        Status {
            seq: s.status_seq,
            name: s.settings.name.clone(),
            platform: Platform::current(),
            form: self.0.host.form,
            look: self.my_look(&s),
            battery: s.battery.map(|b| b.0),
            charging: s.battery.is_some_and(|b| b.1),
            ..Default::default()
        }
    }

    fn my_look(&self, s: &State) -> String {
        let host = &self.0.host;
        s.settings.look.clone().unwrap_or_else(|| catalog::device(&host.model, Platform::current(), host.form).into())
    }

    /// A un desconocido solo se le dice el nombre y el tipo de equipo.
    fn status_for(&self, id: DeviceId) -> Status {
        let mut status = self.my_status();
        let s = self.state();
        if s.trusted(id).is_some() {
            status.headsets = s.headsets_for(id);
            if s.settings.family.has(id) {
                status.headset_choices = s.settings.headset_choices.clone();
            }
            return status;
        }
        Status {
            name: status.name,
            platform: status.platform,
            form: status.form,
            seq: status.seq,
            ..Default::default()
        }
    }

    async fn exchange_status(&self, id: DeviceId, conn: &Connection) {
        if let Ok(Reply::Status(theirs)) = request(conn, &Request::Status(self.status_for(id))).await {
            self.on_status(id, theirs);
        }
    }

    pub(crate) fn broadcast_status(&self) {
        for (id, conn) in self.state().trusted_links() {
            self.spawn(|n| async move { n.exchange_status(id, &conn).await });
        }
    }

    pub(crate) fn on_status(&self, id: DeviceId, mut status: Status) {
        status.name = clean_name(&status.name);
        status.battery = status.battery.map(|b| b.min(100));
        status.headsets.truncate(16);
        status.headsets = audio::unify(std::mem::take(&mut status.headsets));
        status.look = catalog::clean(&status.look);
        let (mut renamed, mut chosen) = (false, false);
        {
            let mut s = self.state();
            let late = s.status.get(&id).is_some_and(|known| status.seq < known.seq);
            if late || s.link(id).is_none() {
                return;
            }
            if s.settings.family.has(id) {
                chosen = s.settings.headset_choices.merge(std::mem::take(&mut status.headset_choices));
            }
            renamed |= s.settings.trusted.get_mut(&id).is_some_and(|t| {
                let known = (&t.name, t.platform, t.form, &t.look);
                if known == (&status.name, status.platform, status.form, &status.look) {
                    return false;
                }
                (t.name, t.look) = (status.name.clone(), status.look.clone());
                (t.platform, t.form) = (status.platform, status.form);
                true
            });
            s.status.insert(id, status);
        }
        if renamed || chosen { self.save() } else { self.touch() }
        if chosen {
            self.broadcast_status();
        }
    }

    async fn handle(&self, id: DeviceId, conn: Connection, mut send: SendStream, mut recv: RecvStream) -> Result<()> {
        let trust = self.state().trusted(id).map(|t| t.prefs);
        let limit = if trust.is_some() { LIMIT_TRUSTED } else { LIMIT_STRANGER };
        let req: Request = tokio::time::timeout(REPLY_TIMEOUT, recv_msg(&mut recv, limit))
            .await
            .map_err(|_| Error::Timeout)??;

        let outcome = match (req, trust) {
            (Request::Status(theirs), _) => {
                self.on_status(id, theirs);
                Ok(Reply::Status(self.status_for(id)))
            }
            (Request::Pair { commit, name, platform, form, family }, _) => {
                return self.respond_pair(id, conn, send, recv, commit, (name, platform, form), family).await;
            }
            (Request::Offer { transfer, name, files }, _) => {
                return self.receive_offer(id, conn, send, recv, transfer, name, files).await;
            }
            (_, None) => Err(Error::NotTrusted),
            (Request::Clip(clip), Some(prefs)) => {
                self.on_remote_clip(id, clip, prefs);
                Ok(Reply::Ok)
            }
            // Desde lejos solo se quedarían sin nadie: el Bluetooth no llega.
            (Request::ReleaseHeadset { .. } | Request::TakeHeadset { .. }, _) if !self.state().close_by(id) => {
                Err(Error::TooFar(self.state().settings.name.clone()))
            }
            (Request::ReleaseHeadset { address, auto }, Some(prefs)) if prefs.headsets => {
                self.release_headset(id, &address, auto).await.map(|_| Reply::Ok)
            }
            (Request::TakeHeadset { address }, Some(prefs)) if prefs.headsets => {
                self.take_headset(&address).await.map(|_| Reply::Ok)
            }
            (Request::ReleaseHeadset { .. } | Request::TakeHeadset { .. }, _) => {
                Err(Error::HeadsetBusy("este equipo no comparte sus cascos".into()))
            }
            (Request::OpenUrl { url }, _) => {
                if is_web_url(&url) {
                    let from = self.state().name_of(id);
                    self.emit(Event::OpenUrl { from, url });
                    Ok(Reply::Ok)
                } else {
                    Err(Error::Protocol("enlace".into()))
                }
            }
            (Request::Unpair, _) => {
                self.distrust(id);
                Ok(Reply::Ok)
            }
            (Request::Family(theirs), _) => {
                self.on_family(id, theirs).then(|| Reply::Family(self.relatives())).ok_or(Error::NotTrusted)
            }
        };
        let reply = outcome.unwrap_or_else(|e| Reply::Err(e.to_string()));
        send_msg(&mut send, &reply).await?;
        send.finish()?;
        Ok(())
    }

    // ---- Emparejado -----------------------------------------------------------

    fn trust(&self, id: DeviceId, conn: &Connection, owner: Owner) {
        {
            let mut s = self.state();
            let (platform, form) = s.look_of(id);
            let name = s.name_of(id);
            let new = s.trusted(id).is_none();
            let entry = s.settings.trusted.entry(id).or_default();
            *entry = Trusted { name, platform, form, ..entry.clone() };
            match owner {
                Owner::Same { at, mark } => {
                    if !new && entry.prefs == DevicePrefs::GUEST {
                        entry.prefs = DevicePrefs::default();
                    }
                    s.settings.family.join(self.id(), id, at, mark);
                }
                Owner::Other if new => entry.prefs = DevicePrefs::GUEST,
                Owner::Other | Owner::Unknown => {}
            }
        }
        self.remember_address(id, conn);
        self.save();
        let conn = conn.clone();
        // Ahora sí: batería, cascos y el resto de la familia.
        self.spawn(|n| async move {
            n.exchange_status(id, &conn).await;
            n.exchange_family(id, &conn).await;
        });
        self.spread_family(Some(id));
    }

    fn distrust(&self, id: DeviceId) {
        let me = self.id();
        let relative = {
            let mut s = self.state();
            let relative = s.settings.family.has(id);
            if relative {
                s.settings.family.remove(id, me, now_ms());
            }
            s.settings.trusted.remove(&id);
            s.status.remove(&id);
            s.clips.retain(|(c, _)| c.origin != id);
            for t in s.transfers.iter().filter(|t| t.peer == id) {
                t.cancel.cancel();
            }
            let open = s.open_links(id);
            if !open.is_empty() {
                // Deja salir la respuesta antes de cerrar.
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    open.iter().for_each(|c| c.close(UNPAIRED, b"unpaired"));
                });
            }
            relative
        };
        self.save();
        if relative {
            self.spread_family(None);
        }
    }

    fn introduce(&self, id: DeviceId, (name, platform, form): (String, Platform, Form)) {
        let status = Status { name: clean_name(&name), platform, form, ..Default::default() };
        self.state().status.insert(id, status);
    }

    async fn pair_over(&self, conn: Connection) -> Result<()> {
        let id = peer_id(&conn)?;
        let (mut send, mut recv) = conn.open_bi().await?;
        let mine = pairing::nonce();
        let me = self.my_status();
        let req = Request::Pair {
            commit: pairing::commit(&mine),
            name: me.name,
            platform: me.platform,
            form: me.form,
            family: true,
        };
        send_msg(&mut send, &req).await?;
        let msg = tokio::time::timeout(REPLY_TIMEOUT, recv_msg(&mut recv, LIMIT_STRANGER)).await;
        let PairMsg::Nonce { nonce, name, platform, form, family } = msg.map_err(|_| Error::Timeout)?.map_err(|_| Error::Declined)?
        else {
            return Err(Error::BadPairing);
        };
        self.introduce(id, (name, platform, form));
        send_msg(&mut send, &PairMsg::Reveal { nonce: mine }).await?;
        let code = pairing::code(self.id(), id, &mine, &nonce);
        self.settle_pair(id, &conn, send, recv, code, family).await
    }

    async fn respond_pair(
        &self, id: DeviceId, conn: Connection, mut send: SendStream, mut recv: RecvStream, commit: [u8; 32],
        who: (String, Platform, Form), family: bool,
    ) -> Result<()> {
        {
            let s = self.state();
            let busy = s.prompts.iter().any(|(p, _)| matches!(p.kind, PromptKind::Pair { .. }));
            // Uno ya emparejado puede pedirlo siempre: así pasa a ser de la familia.
            if busy || (s.visibility() != Visibility::Everyone && s.trusted(id).is_none()) {
                return Err(Error::Declined); // cerrar el stream ya comunica el rechazo
            }
        }
        self.introduce(id, who);
        let mine = pairing::nonce();
        let me = self.my_status();
        let hello =
            PairMsg::Nonce { nonce: mine, name: me.name, platform: me.platform, form: me.form, family: true };
        send_msg(&mut send, &hello).await?;
        let msg = tokio::time::timeout(REPLY_TIMEOUT, recv_msg(&mut recv, LIMIT_STRANGER)).await;
        match msg.map_err(|_| Error::Timeout)?? {
            PairMsg::Reveal { nonce } if pairing::commit(&nonce) == commit => {
                let code = pairing::code(id, self.id(), &nonce, &mine);
                self.settle_pair(id, &conn, send, recv, code, family).await
            }
            _ => Err(Error::BadPairing),
        }
    }

    /// Muestra el código en los dos lados y solo confía si las dos personas aceptan. Son de la misma familia si las dos
    /// lo dicen; `family` es si el otro equipo sabe de eso.
    async fn settle_pair(
        &self, id: DeviceId, conn: &Connection, mut send: SendStream, mut recv: RecvStream, code: String, family: bool,
    ) -> Result<()> {
        let joinable = family && !self.state().settings.family.has(id);
        let (prompt, mine) = self.ask(id, PromptKind::Pair { code, answered: false, joinable });
        let _cleanup = Cleanup(self.clone(), prompt);
        let theirs = async {
            if !matches!(recv_msg(&mut recv, LIMIT_STRANGER).await, Ok(PairMsg::Verdict(true))) {
                return None;
            }
            if !family {
                return Some((false, 0, 0));
            }
            match recv_msg(&mut recv, LIMIT_STRANGER).await {
                Ok(PairMsg::Own { mine, clock, mark }) => Some((mine, clock, mark)),
                _ => None,
            }
        };
        tokio::pin!(theirs);
        let owner = tokio::time::timeout(PROMPT_TIMEOUT, async {
            let mut answer = mine;
            let (mut ours, mut said) = (None, None);
            loop {
                tokio::select! {
                    a = &mut answer, if ours.is_none() => {
                        let mut a = a.unwrap_or_default();
                        // Si ya es de la familia no se pregunta: puede que quien se fuera sea el otro.
                        a.mine |= family && !joinable;
                        let _ = send_msg(&mut send, &PairMsg::Verdict(a.accept)).await;
                        if !a.accept {
                            return None;
                        }
                        let (clock, mark) = {
                            let s = self.state();
                            (s.settings.family.clock(now_ms()), s.settings.family.mark(self.id()))
                        };
                        if family {
                            let _ = send_msg(&mut send, &PairMsg::Own { mine: a.mine, clock, mark }).await;
                        }
                        ours = Some((a.mine, clock));
                    }
                    t = &mut theirs, if said.is_none() => said = Some(t?),
                }
                if let (Some((mine, clock)), Some((also, their_clock, mark))) = (ours, said) {
                    return Some(match (family, mine && also) {
                        (false, _) => Owner::Unknown,
                        (true, true) => Owner::Same { at: clock.max(their_clock), mark },
                        (true, false) => Owner::Other,
                    });
                }
            }
        })
        .await
        .map_err(|_| Error::Timeout)?;
        let _ = send.finish();
        self.trust(id, conn, owner.ok_or(Error::Declined)?);
        Ok(())
    }

    // ---- Familia --------------------------------------------------------------

    /// La lista que se cuenta a los demás, con lo que hace falta para dibujar y encontrar a cada uno.
    fn relatives(&self) -> Vec<Relative> {
        let me = self.my_status();
        let s = self.state();
        let list = s.settings.family.iter().map(|(id, member)| {
            let t = s.trusted(id).filter(|_| !member.gone).cloned().unwrap_or_default();
            let blank = Relative {
                id, member, name: t.name, platform: t.platform, form: t.form, look: t.look,
                addr: t.last_addr.filter(|a| network::clean_addr(*a)),
                spots: t.spots, spots_at: t.spots_at,
            };
            if id != self.id() {
                return blank;
            }
            Relative {
                name: me.name.clone(), platform: me.platform, form: me.form, look: me.look.clone(),
                spots: s.spots.clone(), spots_at: s.spots_at, ..blank
            }
        });
        list.collect()
    }

    async fn exchange_family(&self, id: DeviceId, conn: &Connection) {
        if !self.state().settings.family.has(id) {
            return;
        }
        if let Ok(Reply::Family(theirs)) = request(conn, &Request::Family(self.relatives())).await {
            self.on_family(id, theirs);
        }
    }

    /// Cuenta la familia a los que están conectados. Los demás la recibirán al volver.
    pub(crate) fn spread_family(&self, except: Option<DeviceId>) {
        let links = {
            let s = self.state();
            let mut links = s.trusted_links();
            links.retain(|(id, _)| Some(*id) != except && s.settings.family.has(*id));
            links
        };
        for (id, conn) in links {
            self.spawn(|n| async move { n.exchange_family(id, &conn).await });
        }
    }

    /// Junta la lista que manda otro equipo. Devuelve si era de la familia, que es a quien se le hace caso.
    fn on_family(&self, from: DeviceId, mut theirs: Vec<Relative>) -> bool {
        let me = self.id();
        let (changes, by, names, moved) = {
            let mut s = self.state();
            if !s.settings.family.has(from) || theirs.len() > MAX_RELATIVES {
                return false;
            }
            let list: Vec<_> = theirs.iter().map(|r| (r.id, r.member)).collect();
            let mark = s.settings.family.mark(me);
            let changes = s.settings.family.merge(me, from, &list, now_ms());
            let mut names = Vec::new();
            let mut moved = false;
            if !changes.expelled {
                let places: Vec<_> = theirs
                    .iter_mut()
                    .filter(|r| r.spots_at > 0)
                    .map(|r| (r.id, network::clean_spots(std::mem::take(&mut r.spots)), r.spots_at))
                    .collect();
                for r in theirs.into_iter().filter(|r| changes.joined.contains(&r.id)) {
                    let known = s.trusted(r.id).cloned().unwrap_or_default();
                    let new = Trusted {
                        name: clean_name(&r.name),
                        platform: r.platform,
                        form: r.form,
                        look: catalog::clean(&r.look),
                        last_addr: known.last_addr.or(r.addr.filter(|a| network::clean_addr(*a))),
                        custom_look: known.custom_look,
                        prefs: DevicePrefs::default(),
                        ..known
                    };
                    // Los que ya estaban antes de llegar este equipo no son noticia.
                    if r.member.at > mark {
                        names.push(new.name.clone());
                    }
                    s.settings.trusted.insert(r.id, new);
                    s.dialing.remove(&r.id);
                }
                moved = places.into_iter().fold(false, |any, (id, spots, at)| s.moved(me, from, id, spots, at) || any);
            }
            (changes, s.name_of(from), names, moved)
        };
        if changes.expelled {
            self.leave_family(from);
            return true;
        }
        for &id in &changes.left {
            self.distrust(id);
        }
        for name in names {
            self.emit(Event::Joined { name, by: by.clone() });
        }
        if changes.any || moved {
            self.save();
            self.spread_family(Some(from));
            self.reconnect();
        }
        true
    }

    /// Quita a un miembro, que puede ser este mismo equipo, y lo cuenta a todos los que estén.
    async fn remove_relative(&self, id: DeviceId) {
        let me = self.id();
        let links = {
            let mut s = self.state();
            let mut links = s.trusted_links();
            links.retain(|(peer, _)| s.settings.family.has(*peer));
            s.settings.family.remove(id, me, now_ms());
            links
        };
        self.save();
        let list = self.relatives();
        let mut told = tokio::task::JoinSet::new();
        for (_, conn) in links {
            let req = Request::Family(list.clone());
            told.spawn(async move { drop(request(&conn, &req).await) });
        }
        // Quien no conteste enseguida se enterará al volver a conectarse.
        let _ = tokio::time::timeout(Duration::from_secs(3), async { while told.join_next().await.is_some() {} }).await;
        if id == me { self.forget_family() } else { self.distrust(id) }
    }

    /// Otro equipo ha quitado a este.
    fn leave_family(&self, by: DeviceId) {
        let by = self.state().name_of(by);
        self.forget_family();
        self.emit(Event::Removed { by });
    }

    /// Deja de confiar en toda la familia sin tocar la de los demás.
    fn forget_family(&self) {
        let others: Vec<_> = {
            let mut s = self.state();
            let others = s.settings.family.others(self.id()).collect();
            s.settings.family.clear();
            others
        };
        for id in others {
            self.distrust(id);
        }
    }

    // ---- Preguntas ------------------------------------------------------------

    fn ask(&self, id: DeviceId, kind: PromptKind) -> (u64, oneshot::Receiver<Answer>) {
        let (tx, rx) = oneshot::channel();
        let prompt = {
            let mut s = self.state();
            let (platform, form) = s.look_of(id);
            let prompt = Prompt {
                id: pairing::random_u64(),
                device: id,
                device_name: s.name_of(id),
                platform,
                form,
                look: s.drawing_of(id).0,
                trusted: s.trusted(id).is_some(),
                kind,
            };
            s.prompts.push((prompt.clone(), Some(tx)));
            prompt
        };
        let prompt_id = prompt.id;
        self.emit(Event::Prompt(prompt));
        self.touch();
        (prompt_id, rx)
    }

    pub(crate) async fn ask_and_wait(&self, id: DeviceId, kind: PromptKind) -> bool {
        let (prompt, rx) = self.ask(id, kind);
        let _cleanup = Cleanup(self.clone(), prompt);
        matches!(tokio::time::timeout(PROMPT_TIMEOUT, rx).await, Ok(Ok(Answer { accept: true, .. })))
    }

    // ---- Portapapeles ---------------------------------------------------------

    fn watch_clipboard(&self) {
        let backend = self.0.host.clipboard.clone().expect("comprobado");
        let (tx, rx) = std_mpsc::channel::<ClipContent>();
        let _ = self.0.clip_writes.set(tx);
        let (weak, rt) = (Arc::downgrade(&self.0), tokio::runtime::Handle::current());
        let read = |b: &dyn Clipboard| match b.read() {
            ClipRead::Content(c) if c.within_limits() => Some(c),
            _ => None,
        };
        std::thread::Builder::new()
            .name("nexo-clipboard".into())
            .spawn(move || {
                let mut count = backend.change_count();
                let mut last = read(&*backend).map(|c| c.fingerprint());
                loop {
                    let write = match rx.recv_timeout(CLIP_POLL) {
                        Ok(content) => Some(content),
                        Err(std_mpsc::RecvTimeoutError::Timeout) => None,
                        Err(std_mpsc::RecvTimeoutError::Disconnected) => return,
                    };
                    let Some(inner) = weak.upgrade() else { return };
                    if inner.stop.is_cancelled() {
                        return;
                    }
                    if let Some(content) = write {
                        if let Err(e) = backend.write(&content) {
                            tracing::warn!("portapapeles: {e}");
                        }
                        // Se relee porque el sistema puede normalizar el contenido y,
                        // sin esto, lo tomaríamos por una copia nueva: eco infinito.
                        last = read(&*backend).map(|c| c.fingerprint()).or(Some(content.fingerprint()));
                        count = backend.change_count();
                        continue;
                    }
                    let now = backend.change_count();
                    if now.is_some() && now == count {
                        continue;
                    }
                    count = now;
                    let Some(content) = read(&*backend) else { continue };
                    let print = content.fingerprint();
                    if last != Some(print) {
                        last = Some(print);
                        let _guard = rt.enter();
                        Nexo(inner).on_local_clip(content);
                    }
                }
            })
            .expect("hilo del portapapeles");
    }

    fn on_local_clip(&self, content: ClipContent) {
        if self.state().settings.clipboard {
            self.spread_clip(content, None, false);
        }
    }

    /// `asked`: lo ha pedido la persona. Lo que sale solo no manda imágenes pesadas fuera de la red local: pueden ir con
    /// los datos del móvil.
    fn spread_clip(&self, content: ClipContent, to: Option<DeviceId>, asked: bool) -> usize {
        let me = self.id();
        let heavy = !asked && matches!(&content, ClipContent::Image { png, .. } if png.len() > CLIP_FAR);
        let (clip, targets) = {
            let mut s = self.state();
            // La hora de partida evita volver a contar desde cero tras un reinicio.
            s.clock = (s.clock + 1).max(now_ms());
            let clip = Clip { id: pairing::random_u64(), origin: me, clock: s.clock, content };
            s.push_clip(clip.clone());
            let mut targets = s.trusted_links();
            targets.retain(|(id, _)| {
                to.map_or_else(|| s.trusted(*id).is_some_and(|t| t.prefs.clipboard), |to| to == *id)
                    && (!heavy || s.close_by(*id))
            });
            (clip, targets)
        };
        self.touch();
        let count = targets.len();
        for (id, conn) in targets {
            let req = Request::Clip(clip.clone());
            self.spawn(|_| async move {
                if let Err(e) = request(&conn, &req).await {
                    tracing::debug!("portapapeles hacia {id:?}: {e}");
                }
            });
        }
        count
    }

    fn on_remote_clip(&self, from: DeviceId, clip: Clip, prefs: DevicePrefs) {
        let name = {
            let mut s = self.state();
            // Solo compite lo copiado casi a la vez; pasado eso manda lo último, aunque el reloj del otro atrase.
            let recent = now_ms().saturating_sub(CLIP_RACE.as_millis() as u64);
            let newest = s.clips.front().filter(|(_, at)| *at >= recent).map(|(c, _)| (c.clock, c.origin));
            if !s.settings.clipboard || !prefs.clipboard || clip.origin != from || !clip.content.within_limits() {
                return;
            }
            s.clock = s.clock.max(clip.clock);
            if newest.is_some_and(|n| (clip.clock, clip.origin) <= n) {
                return;
            }
            s.push_clip(clip.clone());
            s.name_of(from)
        };
        if let Some(tx) = self.0.clip_writes.get() {
            let _ = tx.send(clip.content);
        }
        self.emit(Event::ClipReceived { from: name });
        self.touch();
    }
}

impl State {
    /// `from` cuenta en qué direcciones escucha `id`. De las suyas manda lo que diga él; de las de otro, lo más reciente.
    /// Devuelve si hay algo que contar a los demás. Los equipos de otras personas ni las reciben ni las dan.
    fn moved(&mut self, me: DeviceId, from: DeviceId, id: DeviceId, spots: Vec<Spot>, at: u64) -> bool {
        if id == me {
            // Alguien guarda unas más nuevas que las de verdad: el reloj se atrasó. Se adelanta la marca y se repite.
            let late = at > self.spots_at && spots != self.spots;
            self.spots_at = self.spots_at.max(at.saturating_add(u64::from(late)));
            return late;
        }
        if !self.settings.family.has(id) {
            return false;
        }
        let Some(t) = self.settings.trusted.get_mut(&id) else { return false };
        if id != from && at <= t.spots_at {
            return false;
        }
        t.spots_at = at;
        if t.spots == spots {
            return false;
        }
        t.spots = spots;
        self.dialing.remove(&id);
        true
    }

    fn push_clip(&mut self, clip: Clip) {
        let print = clip.content.fingerprint();
        self.clips.retain(|(c, _)| c.content.fingerprint() != print);
        self.clips.push_front((clip, now_ms()));
        self.clips.truncate(CLIP_HISTORY);
    }
}

/// De quién es el equipo que se acaba de emparejar.
enum Owner {
    /// De la misma persona: lo han dicho en los dos.
    Same { at: u64, mark: u64 },
    Other,
    /// La app del otro equipo es anterior a las familias.
    Unknown,
}

/// Retira la pregunta de la pantalla pase lo que pase con la petición.
struct Cleanup(Nexo, u64);

impl Drop for Cleanup {
    fn drop(&mut self) {
        self.0.state().prompts.retain(|(p, _)| p.id != self.1);
        self.0.touch();
    }
}

pub(crate) async fn request(conn: &Connection, req: &Request) -> Result<Reply> {
    // Conectar unos cascos puede llevar varios intentos de varios segundos.
    let limit = if matches!(req, Request::TakeHeadset { .. }) { REPLY_TIMEOUT * 3 } else { REPLY_TIMEOUT };
    tokio::time::timeout(limit, async {
        let (mut send, mut recv) = conn.open_bi().await?;
        send_msg(&mut send, req).await?;
        let _ = send.finish();
        recv_msg(&mut recv, LIMIT_STRANGER).await
    })
    .await
    .map_err(|_| Error::Timeout)?
}

pub(crate) fn expect_ok(reply: Reply) -> Result<()> {
    match reply {
        Reply::Err(e) => Err(Error::Remote(e)),
        _ => Ok(()),
    }
}

/// Los nombres llegan de otros equipos: sin controles y con longitud acotada.
pub(crate) fn clean_name(name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).take(48).collect();
    let name = name.trim();
    if name.is_empty() { "Sin nombre".into() } else { name.into() }
}

/// Los únicos enlaces que se abren en otro equipo.
pub fn is_web_url(url: &str) -> bool {
    let lower = url.get(..8).unwrap_or(url).to_ascii_lowercase();
    (lower.starts_with("https://") || lower.starts_with("http://"))
        && url.len() < 8192
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn clip_view(clip: &Clip, at: u64) -> ClipView {
    let (image, text) = match &clip.content {
        ClipContent::Text { text } => (None, text.trim().chars().take(400).collect()),
        ClipContent::Image { width, height, .. } => (Some((*width, *height)), String::new()),
    };
    ClipView { id: clip.id, origin: clip.origin, at, image, text }
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Borra los parciales abandonados hace más de una semana.
fn sweep_partials(downloads: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(partial_dir(downloads)) else { return };
    for entry in entries.flatten() {
        let old = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        let ours = entry.path().extension().is_some_and(|e| e == "nexo-part");
        if ours && old.is_some_and(|age| age > Duration::from_secs(7 * 86_400)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
#[test]
fn only_web_links_open() {
    assert!(is_web_url("https://ejemplo.es/a?b=1"));
    for bad in ["file:///etc/passwd", "javascript:alert(1)", "ms-msdt:/id", "https://a b", "http"] {
        assert!(!is_web_url(bad), "{bad}");
    }
}
