//! Envío de archivos: oferta, aceptación, datos en paralelo, reanudación y verificación.

use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use bytes::Bytes;
use quinn::{Connection, RecvStream, SendStream, VarInt};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    sync::mpsc,
    task::JoinSet,
};
use tokio_util::sync::CancellationToken;

use crate::{
    engine::{Event, Nexo, State, now_ms},
    error::{Error, Result},
    fast::{Door, Line, WORTH_IT},
    files::{self, Local, Shared, Source},
    identity::DeviceId,
    network::Via,
    pairing::random_u64,
    protocol::{FileHead, LIMIT_TRUSTED, MAX_FILES, OfferReply, OfferedFile, Request},
    snapshot::{PromptKind, TransferState, TransferView},
    store::Visibility,
    transport::{frame, recv_msg, send_msg},
};

const CHUNK: usize = 512 << 10;
const PARALLEL: usize = 4;
/// Bloques en espera entre el disco y la red, para que ninguno de los dos pare al otro.
const AHEAD: usize = 8;
/// En cuántos tramos se parte un envío para dibujar su velocidad.
const STRETCHES: usize = 60;
const CANCELLED: VarInt = VarInt::from_u32(7);
/// Quien cancela lo corta todo a la vez, y el aviso de que ha cancelado puede no ser lo primero que llega.
const GRACE: Duration = Duration::from_secs(1);
/// Cuánto se va directamente por QUIC a quien no dejó entrar por TCP.
const SHUT: Duration = Duration::from_secs(120);

pub(crate) struct Transfer {
    id: u64,
    at: u64,
    pub peer: DeviceId,
    outgoing: bool,
    title: String,
    files: usize,
    size: u64,
    done: Arc<AtomicU64>,
    /// Velocidad de ahora mismo y, al terminar, la media.
    rate: u64,
    trace: Trace,
    /// Lo que el receptor ya tenía de un intento anterior: no ha viajado ahora.
    resumed: u64,
    since: Option<Instant>,
    pub state: TransferState,
    error: Option<String>,
    pub cancel: CancellationToken,
    paths: Vec<PathBuf>,
}

/// Velocidad en cada tramo del envío: la suma ponderada por el tiempo y ese tiempo.
#[derive(Default)]
struct Trace(Vec<(f64, f64)>);

impl Trace {
    /// `at` es la parte del envío que ya ha pasado, de 0 a 1.
    fn add(&mut self, at: f64, rate: f64, secs: f64) {
        let len = ((at * STRETCHES as f64) as usize + 1).min(STRETCHES);
        if len <= self.0.len() {
            let last = self.0.last_mut().expect("tiene al menos `len`");
            *last = (last.0 + rate * secs, last.1 + secs);
        } else {
            // Los tramos que han pasado entre dos medidas iban todos a esta velocidad.
            let share = secs / (len - self.0.len()) as f64;
            self.0.resize(len, (rate * share, share));
        }
    }

    fn view(&self) -> Vec<u64> {
        self.0.iter().map(|(sum, secs)| if *secs > 0.0 { (sum / secs) as u64 } else { 0 }).collect()
    }
}

impl Transfer {
    fn begin(&mut self, resumed: u64) {
        (self.state, self.resumed, self.since) = (TransferState::Active, resumed, Some(Instant::now()));
        // Esos tramos quedan a cero: están hechos, pero no hay velocidad que contar.
        let skipped = (resumed * STRETCHES as u64).checked_div(self.size).unwrap_or(0);
        self.trace.0.resize(skipped as usize, (0.0, 0.0));
    }

    pub fn view(&self, s: &State) -> TransferView {
        TransferView {
            id: self.id,
            at: self.at,
            device: self.peer,
            device_name: s.name_of(self.peer),
            outgoing: self.outgoing,
            title: self.title.clone(),
            files: self.files,
            size: self.size,
            done: self.done.load(Relaxed).min(self.size),
            rate: self.rate,
            // Solo mientras se dibuja: el estado se manda entero varias veces por segundo.
            speeds: if self.state == TransferState::Active { self.trace.view() } else { Vec::new() },
            state: self.state,
            error: self.error.clone(),
            paths: self.paths.clone(),
        }
    }
}

/// Un envío que estamos recibiendo.
pub(crate) struct Incoming {
    files: Vec<Plan>,
    done: Arc<AtomicU64>,
    cancel: CancellationToken,
    results: mpsc::UnboundedSender<Result<PathBuf>>,
}

struct Plan {
    offered: OfferedFile,
    partial: PathBuf,
    offset: u64,
    dir: PathBuf,
    name: String,
    claimed: AtomicBool,
}

impl Nexo {
    /// Envía archivos y carpetas. Devuelve enseguida; el progreso va en el snapshot.
    pub fn send(&self, to: DeviceId, paths: Vec<PathBuf>) -> u64 {
        let title = paths
            .first()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.send_sources(to, title, paths.len(), move || files::collect(&paths))
    }

    /// Como [`Nexo::send`], para contenido que presta otra app.
    pub fn send_shared(&self, to: DeviceId, shared: Vec<Shared>) -> u64 {
        let title = shared.first().and_then(|f| f.name.split('/').next()).unwrap_or_default().to_owned();
        self.send_sources(to, title, shared.len(), move || files::shared(shared))
    }

    fn send_sources(
        &self, to: DeviceId, title: String, count: usize,
        collect: impl FnOnce() -> Result<Vec<Source>> + Send + 'static,
    ) -> u64 {
        let (id, done, cancel) = self.track(to, true, random_u64(), title, count, 0, TransferState::Waiting);
        self.spawn(|n| async move {
            let work = async {
                let sources = tokio::task::spawn_blocking(collect)
                    .await
                    .map_err(|e| Error::Net(e.to_string()))??;
                n.update(id, |t| {
                    t.files = sources.len();
                    t.size = sources.iter().map(|s| s.offered.size).sum();
                });
                let conn = n.connect(to).await?;
                n.push(&conn, to, id, sources, &done, &cancel).await
            };
            let res = tokio::select! {
                r = work => r,
                _ = cancel.cancelled() => Err(Error::Cancelled),
            };
            n.finish(id, res.map(|_| Vec::new()));
        });
        id
    }

    pub fn cancel(&self, transfer: u64) {
        if let Some(t) = self.state().transfers.iter().find(|t| t.id == transfer) {
            t.cancel.cancel();
        }
    }

    pub fn clear_transfers(&self) {
        self.state().transfers.retain(|t| !t.state.finished());
        self.touch();
    }

    /// El camino rápido, si se puede. Si no, se recuerda para no volver a esperar en cada envío.
    pub(crate) async fn enter(&self, conn: &Connection, to: DeviceId, port: u16) -> Option<Line> {
        match self.0.transport.enter(conn, to, port).await {
            Ok(line) => Some(line),
            Err(e) => {
                tracing::debug!("{to:?}: los archivos van por QUIC: {e}");
                self.state().shut.insert(to, Instant::now());
                None
            }
        }
    }

    async fn push(
        &self, conn: &Connection, to: DeviceId, id: u64, sources: Vec<Source>, done: &Arc<AtomicU64>, cancel: &CancellationToken,
    ) -> Result<()> {
        let (mut send, mut recv) = conn.open_bi().await?;
        // Si cancelamos, el futuro se descarta y el otro extremo ve este código.
        let mut guard = ResetOnDrop { armed: true, send: &mut send };
        let name = self.my_status().name;
        let files = sources.iter().map(|s| s.offered.clone()).collect();
        send_msg(guard.send, &Request::Offer { transfer: id, name, files }).await?;

        let (offsets, tcp) = match recv_msg(&mut recv, LIMIT_TRUSTED).await? {
            OfferReply::Accept { offsets, tcp } if offsets.len() == sources.len() => (offsets, tcp),
            OfferReply::Failed(e) => return Err(Error::Remote(e)),
            _ => return Err(Error::Declined),
        };
        self.update(id, |t| t.begin(offsets.iter().sum()));
        self.start_meter();

        let tcp = tcp.filter(|_| !self.state().shut.get(&to).is_some_and(|t| t.elapsed() < SHUT));
        let queue: Vec<_> = sources.into_iter().zip(offsets).enumerate().rev().collect();
        let lanes = queue.len().min(PARALLEL);
        let queue = Arc::new(Mutex::new(queue));
        let mut jobs = JoinSet::new();
        for _ in 0..lanes {
            let (n, conn, queue, done) = (self.clone(), conn.clone(), queue.clone(), done.clone());
            jobs.spawn(async move {
                let mut line = match tcp {
                    Some(port) => n.enter(&conn, to, port).await,
                    None => None,
                };
                loop {
                    let next = queue.lock().unwrap().pop();
                    let Some((index, (source, offset))) = next else { break };
                    let head = FileHead { transfer: id, index: index as u32 };
                    push_file(&conn, line.as_mut(), head, source, offset, &done).await?;
                }
                // Se cierra al final del todo: cerrar antes podría descartar lo que aún va de camino.
                Ok::<_, Error>(line)
            });
        }
        let mut lines = Vec::new();
        let verdict = recv_msg::<OfferReply>(&mut recv, LIMIT_TRUSTED);
        tokio::pin!(verdict);
        let outcome = loop {
            tokio::select! {
                v = &mut verdict => break v?,
                Some(job) = jobs.join_next() => match job {
                    Ok(Ok(line)) => lines.extend(line),
                    // El receptor explica el motivo por el canal de control: tiene prioridad.
                    Ok(Err(e)) => match tokio::time::timeout(Duration::from_secs(2), &mut verdict).await {
                        Ok(Ok(v)) => break v,
                        _ => return Err(e),
                    },
                    Err(e) => return Err(Error::Net(e.to_string())),
                },
                _ = cancel.cancelled() => return Err(Error::Cancelled),
            }
        };
        guard.armed = false;
        let _ = guard.send.finish();
        match outcome {
            OfferReply::Done => Ok(()),
            OfferReply::Decline => Err(Error::Cancelled),
            OfferReply::Failed(e) => Err(Error::Remote(e)),
            OfferReply::Accept { .. } => Err(Error::Protocol("respuesta inesperada".into())),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn receive_offer(
        &self, from: DeviceId, conn: Connection, mut send: SendStream, mut recv: RecvStream, id: u64, name: String,
        offered: Vec<OfferedFile>,
    ) -> Result<()> {
        let (prefs, visible, downloads) = {
            let s = self.state();
            (s.trusted(from).map(|t| t.prefs), s.visibility() == Visibility::Everyone, s.settings.downloads.clone())
        };
        let size = offered.iter().try_fold(0u64, |a, f| a.checked_add(f.size));
        let known = self.state().incoming.contains_key(&(from, id));
        let (Some(size), false, 1..=MAX_FILES) = (size, known, offered.len()) else {
            return Err(Error::Protocol("oferta".into()));
        };
        if prefs.is_none() && !visible {
            return Err(Error::NotTrusted);
        }
        if prefs.is_none() {
            self.introduce_stranger(from, &name);
        }
        let title = files::sanitize(&offered[0].path)?.swap_remove(0);
        let (_, done, cancel) =
            self.track(from, false, id, title.clone(), offered.len(), size, TransferState::Waiting);

        // Si quien envía cancela, reinicia su lado del stream de control.
        let gone = {
            let cancel = cancel.clone();
            let mut one = [0u8; 1];
            async move {
                if let Err(quinn::ReadError::Reset(_)) = recv.read(&mut one).await {
                    cancel.cancel();
                }
                std::future::pending::<()>().await
            }
        };
        let work = async {
            if !prefs.is_some_and(|p| p.auto_accept) {
                let kind = PromptKind::Files { title, files: offered.len(), size };
                if !self.ask_and_wait(from, kind).await {
                    return Err(Error::Declined);
                }
            }
            let plans = tokio::task::spawn_blocking(move || plan(&downloads, from, offered))
                .await
                .map_err(|e| Error::Net(e.to_string()))??;
            let offsets: Vec<u64> = plans.iter().map(|p| p.offset).collect();
            let expected = plans.len();
            let (results, mut finished) = mpsc::unbounded_channel();
            let incoming = Arc::new(Incoming { files: plans, done: done.clone(), cancel: cancel.clone(), results });
            self.state().incoming.insert((from, id), incoming.clone());
            let resumed = offsets.iter().sum();
            self.update(id, |t| t.begin(resumed));
            self.start_meter();
            // Fuera de la red local, TCP no gana nada y puede haber quien lo corte.
            let door = if size.saturating_sub(resumed) >= WORTH_IT && self.via_of(&conn) == Via::Lan {
                let door = self.0.transport.open_door(&conn, from).await;
                door.inspect_err(|e| tracing::debug!("sin puerta TCP para {from:?}: {e}")).ok()
            } else {
                None
            };
            let tcp = door.as_ref().and_then(Door::port);
            send_msg(&mut send, &OfferReply::Accept { offsets, tcp }).await?;

            let open = async {
                match door {
                    Some(door) => attend(door, id, incoming).await,
                    None => std::future::pending().await,
                }
            };
            tokio::pin!(open);
            // Al cancelar también se corta esto: se da tiempo a que `gone` lo aclare.
            let closed = async {
                let _ = send.stopped().await;
                tokio::time::sleep(GRACE).await;
            };
            tokio::pin!(closed);
            let mut paths = Vec::with_capacity(expected);
            while paths.len() < expected {
                tokio::select! {
                    r = finished.recv() => paths.push(r.expect("el emisor vive en `incoming`")?),
                    _ = &mut closed => return Err(Error::Lost),
                    never = &mut open => match never {},
                }
            }
            Ok(paths)
        };
        let res = tokio::select! {
            r = work => r,
            _ = cancel.cancelled() => Err(Error::Cancelled),
            _ = gone => unreachable!(),
        };

        cancel.cancel(); // detiene cualquier archivo que siga en marcha
        let incoming = self.state().incoming.remove(&(from, id));
        if let (Some(inc), Err(Error::Cancelled)) = (&incoming, &res) {
            for p in &inc.files {
                let _ = tokio::fs::remove_file(&p.partial).await;
            }
        }
        let downloads = self.state().settings.downloads.clone();
        let _ = tokio::fs::remove_dir(files::partial_dir(&downloads)).await; // solo si está vacía

        let reply = match &res {
            Ok(_) => OfferReply::Done,
            Err(Error::Declined | Error::Cancelled) => OfferReply::Decline,
            Err(e) => OfferReply::Failed(e.to_string()),
        };
        let _ = send_msg(&mut send, &reply).await;
        let _ = send.finish();
        if let Ok(paths) = &res {
            let from = self.state().name_of(from);
            self.emit(Event::FilesReceived { from, paths: top_level(paths, incoming.as_deref()) });
        }
        let res = res.map(|paths| top_level(&paths, incoming.as_deref()));
        self.finish(id, res);
        Ok(())
    }

    fn introduce_stranger(&self, id: DeviceId, name: &str) {
        self.state().status.entry(id).or_default().name = crate::engine::clean_name(name);
    }

    pub(crate) async fn receive_file(&self, from: DeviceId, mut recv: RecvStream) {
        let Ok(Ok(Some(head))) = tokio::time::timeout(Duration::from_secs(10), next_head(&mut recv)).await else { return };
        let incoming = self.state().incoming.get(&(from, head.transfer)).cloned();
        let Some(incoming) = incoming else { return };
        tokio::select! {
            _ = take(&mut recv, &incoming, head.index) => {}
            _ = incoming.cancel.cancelled() => {
                let _ = recv.stop(CANCELLED);
            }
        }
    }

    // ---- Seguimiento ----------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn track(
        &self, peer: DeviceId, outgoing: bool, id: u64, title: String, files: usize, size: u64, state: TransferState,
    ) -> (u64, Arc<AtomicU64>, CancellationToken) {
        let (done, cancel) = (Arc::new(AtomicU64::new(0)), self.0.stop.child_token());
        let mut s = self.state();
        // El historial es una comodidad: con los últimos basta.
        while s.transfers.len() >= 50 {
            let Some(i) = s.transfers.iter().position(|t| t.state.finished()) else { break };
            s.transfers.remove(i);
        }
        s.transfers.push(Transfer {
            id, at: now_ms(), peer, outgoing, title, files, size, done: done.clone(), rate: 0, trace: Trace::default(), resumed: 0,
            since: None, state, error: None,
            cancel: cancel.clone(), paths: Vec::new(),
        });
        drop(s);
        self.touch();
        (id, done, cancel)
    }

    fn update(&self, id: u64, f: impl FnOnce(&mut Transfer)) {
        if let Some(t) = self.state().transfers.iter_mut().rev().find(|t| t.id == id) {
            f(t);
        }
        self.touch();
    }

    fn finish(&self, id: u64, res: Result<Vec<PathBuf>>) {
        self.update(id, |t| {
            let secs = t.since.map_or(0.0, |s| s.elapsed().as_secs_f64());
            // En menos de un segundo la media no dice nada de la red.
            let mean = if secs >= 1.0 { t.size.saturating_sub(t.resumed) as f64 / secs } else { 0.0 };
            t.rate = if res.is_ok() { mean as u64 } else { 0 };
            t.trace = Trace::default();
            match res {
                Ok(paths) => {
                    t.state = TransferState::Done;
                    t.done.store(t.size, Relaxed);
                    t.paths = paths;
                }
                Err(Error::Declined) => t.state = TransferState::Declined,
                Err(Error::Cancelled) => t.state = TransferState::Cancelled,
                Err(e) => {
                    tracing::warn!("transferencia fallida: {e}");
                    t.state = TransferState::Failed;
                    t.error = Some(e.to_string());
                }
            }
        });
    }

    /// Calcula velocidades y refresca la pantalla mientras haya algo en marcha.
    fn start_meter(&self) {
        if self.0.metering.swap(true, Relaxed) {
            return;
        }
        self.spawn(|n| async move {
            let mut last: HashMap<u64, u64> = HashMap::new();
            let mut at = Instant::now();
            loop {
                tokio::time::sleep(Duration::from_millis(150)).await;
                let dt = std::mem::replace(&mut at, Instant::now()).elapsed().as_secs_f64();
                let active = {
                    let mut s = n.state();
                    let mut active = false;
                    for t in s.transfers.iter_mut().filter(|t| t.state == TransferState::Active) {
                        active = true;
                        let done = t.done.load(Relaxed).max(t.resumed);
                        let prev = last.insert(t.id, done).unwrap_or(done);
                        let now = done.saturating_sub(prev) as f64 / dt.max(0.001);
                        t.rate = if t.rate == 0 { now } else { t.rate as f64 * 0.8 + now * 0.2 } as u64;
                        if t.size > 0 && t.rate > 0 {
                            t.trace.add(done as f64 / t.size as f64, t.rate as f64, dt);
                        }
                    }
                    active
                };
                n.touch();
                if !active {
                    n.0.metering.store(false, Relaxed);
                    return;
                }
            }
        });
    }
}

struct ResetOnDrop<'a> {
    armed: bool,
    send: &'a mut SendStream,
}

impl Drop for ResetOnDrop<'_> {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.send.reset(CANCELLED);
        }
    }
}

/// Atiende la puerta mientras dura el envío. Por cada línea llegan varios archivos, uno detrás de otro.
async fn attend(door: Door, transfer: u64, incoming: Arc<Incoming>) -> std::convert::Infallible {
    let door = Arc::new(door);
    let mut lines = JoinSet::new();
    loop {
        tokio::select! {
            // El tope es por si en la red hay alguien llamando sin parar: a él no se le abre, pero cuesta comprobarlo.
            tcp = door.knock(), if lines.len() < 4 * PARALLEL => match tcp {
                Ok(tcp) => {
                    let (door, incoming) = (door.clone(), incoming.clone());
                    lines.spawn(async move {
                        let mut line = match door.admit(tcp).await {
                            Ok(line) => line,
                            Err(e) => return tracing::debug!("no se abre la puerta: {e}"),
                        };
                        while let Ok(Some(head)) = next_head(&mut line).await {
                            if head.transfer != transfer || !take(&mut line, &incoming, head.index).await {
                                break;
                            }
                        }
                    });
                }
                Err(e) => {
                    tracing::debug!("puerta TCP: {e}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            },
            Some(_) = lines.join_next() => {}
        }
    }
}

/// Recibe un archivo y da cuenta de cómo ha ido. Devuelve si detrás puede venir otro.
async fn take(from: &mut (impl AsyncRead + Unpin), incoming: &Incoming, index: u32) -> bool {
    let Some(plan) = incoming.files.get(index as usize) else { return false };
    if plan.claimed.swap(true, Relaxed) {
        return false;
    }
    let res = pull_file(from, plan, &incoming.done, &incoming.cancel).await;
    if matches!(res, Err(Error::Lost)) {
        tokio::time::sleep(GRACE).await;
    }
    let ok = res.is_ok();
    let _ = incoming.results.send(res);
    ok
}

/// Qué archivo viene ahora, o `None` si no hay más.
async fn next_head(from: &mut (impl AsyncRead + Unpin)) -> Result<Option<FileHead>> {
    let mut len = [0; 4];
    if from.read(&mut len[..1]).await.map_err(lost)? == 0 {
        return Ok(None);
    }
    from.read_exact(&mut len[1..]).await.map_err(lost)?;
    let len = u32::from_be_bytes(len) as usize;
    if len > 1024 {
        return Err(Error::Protocol(format!("cabecera de {len} bytes")));
    }
    let mut body = vec![0; len];
    from.read_exact(&mut body).await.map_err(lost)?;
    rmp_serde::from_slice(&body).map(Some).map_err(|e| Error::Protocol(e.to_string()))
}

/// Para la red, cualquier corte es lo mismo: lo que diga el sistema no ayuda a nadie.
fn lost(_: std::io::Error) -> Error {
    Error::Lost
}

async fn push_file(
    conn: &Connection, line: Option<&mut Line>, head: FileHead, src: Source, offset: u64, done: &Arc<AtomicU64>,
) -> Result<()> {
    let Source { offered, local } = src;
    // Antes que nada: si no se puede abrir, el motivo lo sabe este equipo y no el que recibe.
    let file = tokio::task::spawn_blocking(move || match local {
        Local::Path(path) => File::open(path),
        Local::Open(open) => open(),
    })
    .await
    .map_err(|e| Error::Net(e.to_string()))??;
    match line {
        Some(line) => {
            push_blocks(line, head, file, offered, offset, done).await?;
            line.flush().await.map_err(lost)
        }
        None => {
            let mut send = conn.open_uni().await?;
            push_blocks(&mut send, head, file, offered, offset, done).await?;
            Ok(send.finish()?)
        }
    }
}

async fn push_blocks(
    to: &mut (impl AsyncWrite + Unpin), head: FileHead, file: File, offered: OfferedFile, offset: u64,
    done: &Arc<AtomicU64>,
) -> Result<()> {
    to.write_all(&frame(&head)?).await.map_err(lost)?;
    let (tx, mut blocks) = mpsc::channel(AHEAD);
    let reader = tokio::task::spawn_blocking({
        let done = done.clone();
        move || read_blocks(file, &offered, offset, &tx, &done)
    });
    while let Some(block) = blocks.recv().await {
        to.write_all(&block).await.map_err(lost)?;
        done.fetch_add(block.len() as u64, Relaxed);
    }
    let hash = reader.await.map_err(|e| Error::Net(e.to_string()))??;
    to.write_all(hash.as_bytes()).await.map_err(lost)
}

/// Lee el archivo y calcula su huella en un hilo aparte, para que la red no espere al disco ni al revés.
fn read_blocks(
    mut file: File, offered: &OfferedFile, offset: u64, out: &mpsc::Sender<Bytes>, done: &AtomicU64,
) -> Result<blake3::Hash> {
    let (mut hash, mut pos) = (blake3::Hasher::new(), 0u64);
    while pos < offered.size && !out.is_closed() {
        let want = (offered.size - pos).min(CHUNK as u64);
        let mut block = Vec::with_capacity(want as usize);
        if (&mut file).take(want).read_to_end(&mut block)? as u64 != want {
            return Err(Error::Protocol(format!("{} cambió durante el envío", offered.path)));
        }
        hash.update(&block);
        // Lo que el receptor ya tiene se lee para la huella, pero no se envía.
        let skip = offset.saturating_sub(pos).min(want);
        done.fetch_add(skip, Relaxed);
        pos += want;
        if skip < want && out.blocking_send(Bytes::from(block).slice(skip as usize..)).is_err() {
            return Err(Error::Cancelled);
        }
    }
    Ok(hash.finalize())
}

async fn pull_file(
    from: &mut (impl AsyncRead + Unpin), plan: &Plan, done: &Arc<AtomicU64>, cancel: &CancellationToken,
) -> Result<PathBuf> {
    let (tx, blocks) = mpsc::channel(AHEAD);
    let writer = tokio::task::spawn_blocking({
        let (partial, offset, done, cancel) = (plan.partial.clone(), plan.offset, done.clone(), cancel.clone());
        move || write_blocks(&partial, offset, blocks, &done, &cancel)
    });
    let received = pull_blocks(from, plan.offered.size - plan.offset, tx, done).await;
    // Se espera al disco también si la red ha fallado: lo que ya ha llegado sirve para seguir luego.
    let hash = writer.await.map_err(|e| Error::Net(e.to_string()))??;
    if hash != received? {
        let _ = tokio::fs::remove_file(&plan.partial).await;
        return Err(Error::Corrupt(plan.name.clone()));
    }
    let (tmp, dir, name) = (plan.partial.clone(), plan.dir.clone(), plan.name.clone());
    tokio::task::spawn_blocking(move || files::place(&tmp, &dir, &name))
        .await
        .map_err(|e| Error::Net(e.to_string()))?
}

/// Pasa al disco bloques llenos: la red entrega de paquete en paquete, y escribirlos así cuesta más que recibirlos.
async fn pull_blocks(
    from: &mut (impl AsyncRead + Unpin), mut left: u64, out: mpsc::Sender<Vec<u8>>, done: &AtomicU64,
) -> Result<[u8; 32]> {
    while left > 0 {
        let mut block = vec![0; left.min(CHUNK as u64) as usize];
        let mut n = 0;
        while n < block.len() {
            match from.read(&mut block[n..]).await {
                Ok(0) | Err(_) => break,
                Ok(k) => {
                    n += k;
                    done.fetch_add(k as u64, Relaxed);
                }
            }
        }
        let cut = n < block.len();
        block.truncate(n);
        left -= n as u64;
        // Si el disco ha fallado, el motivo lo da quien escribe.
        out.send(block).await.map_err(|_| Error::Lost)?;
        if cut {
            return Err(Error::Lost);
        }
    }
    let mut hash = [0; 32];
    from.read_exact(&mut hash).await.map_err(lost)?;
    Ok(hash)
}

/// Escribe y calcula la huella en un hilo aparte. Termina cuando no van a llegar más bloques.
fn write_blocks(
    partial: &Path, offset: u64, mut blocks: mpsc::Receiver<Vec<u8>>, done: &AtomicU64, cancel: &CancellationToken,
) -> Result<blake3::Hash> {
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mut file = File::options().read(true).write(true).create(true).truncate(false).open(partial)?;
    let mut hash = blake3::Hasher::new();
    let mut buf = vec![0; CHUNK];
    let mut pos = 0u64;
    while pos < offset {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let want = (offset - pos).min(CHUNK as u64) as usize;
        file.read_exact(&mut buf[..want])?;
        hash.update(&buf[..want]);
        pos += want as u64;
        done.fetch_add(want as u64, Relaxed);
    }
    drop(buf);
    file.set_len(offset)?;
    file.seek(SeekFrom::Start(offset))?;
    while let Some(block) = blocks.blocking_recv() {
        hash.update(&block);
        file.write_all(&block)?;
    }
    Ok(hash.finalize())
}

/// Decide dónde irá cada archivo y cuánto se puede reanudar.
fn plan(downloads: &std::path::Path, from: DeviceId, offered: Vec<OfferedFile>) -> Result<Vec<Plan>> {
    static ACTIVE: Mutex<()> = Mutex::new(());
    let _guard = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(files::partial_dir(downloads))?;
    let mut parsed = Vec::with_capacity(offered.len());
    let mut missing = 0u64;
    let mut used = std::collections::HashSet::new();
    for f in offered {
        let parts = files::sanitize(&f.path)?;
        let mut partial = files::partial_path(downloads, from, &f);
        // Dos archivos idénticos en la misma oferta no pueden compartir parcial.
        if !used.insert(partial.clone()) {
            partial = partial.with_file_name(format!("{:x}.nexo-part", random_u64()));
        }
        let have = std::fs::metadata(&partial).map(|m| m.len()).unwrap_or(0);
        let offset = if have <= f.size { have } else { 0 };
        missing = missing.saturating_add(f.size - offset);
        parsed.push((f, parts, partial, offset));
    }
    if fs4::available_space(downloads)? < missing.saturating_add(64 << 20) {
        return Err(Error::NoSpace);
    }
    let mut roots: HashMap<String, PathBuf> = HashMap::new();
    let mut plans = Vec::with_capacity(parsed.len());
    for (offered, mut parts, partial, offset) in parsed {
        let name = parts.pop().expect("sanitize no devuelve vacío");
        let mut dir = downloads.to_path_buf();
        if let Some(root) = parts.first() {
            dir = match roots.get(root) {
                Some(d) => d.clone(),
                None => {
                    let d = files::unique_dir(downloads, root)?;
                    roots.insert(root.clone(), d.clone());
                    d
                }
            };
            dir.extend(&parts[1..]);
        }
        plans.push(Plan { offered, partial, offset, dir, name, claimed: AtomicBool::new(false) });
    }
    Ok(plans)
}

/// Para «mostrar en la carpeta»: los archivos sueltos o la carpeta raíz recibida.
fn top_level(paths: &[PathBuf], incoming: Option<&Incoming>) -> Vec<PathBuf> {
    let Some(base) = incoming.and_then(|i| i.files.first()).and_then(|p| p.partial.parent()?.parent()) else {
        return paths.to_vec();
    };
    let mut out: Vec<PathBuf> = Vec::new();
    for p in paths {
        let Some(first) = p.strip_prefix(base).ok().and_then(|r| r.components().next()) else { continue };
        let top = base.join(first);
        if !out.contains(&top) {
            out.push(top);
        }
        if out.len() >= 100 {
            break;
        }
    }
    out
}

#[cfg(test)]
mod trace_tests {
    use super::*;

    #[test]
    fn every_stretch_keeps_the_speed_it_went_at() {
        let mut t = Trace::default();
        // Dos medidas en el primer tramo, un salto de tres y una parada larga al final.
        t.add(0.001, 100.0, 1.0);
        t.add(0.002, 300.0, 1.0);
        t.add(0.06, 50.0, 0.3);
        t.add(0.06, 0.0, 0.9);
        assert_eq!(t.view().len(), 4);
        assert_eq!(t.view()[..3], [200, 50, 50]);
        assert!(t.view()[3] < 10, "la parada se nota: {:?}", t.view());
        t.add(1.0, 80.0, 1.0);
        assert_eq!((t.view().len(), t.view()[59]), (STRETCHES, 80));
        t.add(1.0, 80.0, 1.0);
        assert_eq!(t.view().len(), STRETCHES);
    }
}
