//! Envío de archivos: oferta, aceptación, datos en paralelo, reanudación y verificación.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant},
};

use quinn::{Connection, RecvStream, SendStream, VarInt};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
    sync::{Semaphore, mpsc},
    task::JoinSet,
};
use tokio_util::sync::CancellationToken;

use crate::{
    engine::{Event, Nexo, State, now_ms},
    error::{Error, Result},
    files::{self, Local, Shared, Source},
    identity::DeviceId,
    pairing::random_u64,
    protocol::{FileHead, LIMIT_TRUSTED, MAX_FILES, OfferReply, OfferedFile, Request},
    snapshot::{PromptKind, TransferState, TransferView},
    store::Visibility,
    transport::{recv_msg, send_msg},
};

const CHUNK: usize = 512 << 10;
const PARALLEL: usize = 4;
/// En cuántos tramos se parte un envío para dibujar su velocidad.
const STRETCHES: usize = 60;
const CANCELLED: VarInt = VarInt::from_u32(7);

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
                n.push(&conn, id, sources, &done, &cancel).await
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

    async fn push(
        &self, conn: &Connection, id: u64, sources: Vec<Source>, done: &Arc<AtomicU64>, cancel: &CancellationToken,
    ) -> Result<()> {
        let (mut send, mut recv) = conn.open_bi().await?;
        // Si cancelamos, el futuro se descarta y el otro extremo ve este código.
        let mut guard = ResetOnDrop { armed: true, send: &mut send };
        let name = self.my_status().name;
        let files = sources.iter().map(|s| s.offered.clone()).collect();
        send_msg(guard.send, &Request::Offer { transfer: id, name, files }).await?;

        let offsets = match recv_msg(&mut recv, LIMIT_TRUSTED).await? {
            OfferReply::Accept { offsets } if offsets.len() == sources.len() => offsets,
            OfferReply::Failed(e) => return Err(Error::Remote(e)),
            _ => return Err(Error::Declined),
        };
        self.update(id, |t| t.begin(offsets.iter().sum()));
        self.start_meter();

        let slots = Arc::new(Semaphore::new(PARALLEL));
        let mut jobs = JoinSet::new();
        for (index, (source, offset)) in sources.into_iter().zip(offsets).enumerate() {
            let (conn, slots, done) = (conn.clone(), slots.clone(), done.clone());
            jobs.spawn(async move {
                let _slot = slots.acquire().await;
                let head = FileHead { transfer: id, index: index as u32 };
                push_file(&conn, head, source, offset, &done).await
            });
        }
        let verdict = recv_msg::<OfferReply>(&mut recv, LIMIT_TRUSTED);
        tokio::pin!(verdict);
        let outcome = loop {
            tokio::select! {
                v = &mut verdict => break v?,
                Some(job) = jobs.join_next() => match job {
                    Ok(Ok(())) => {}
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

    pub(crate) async fn receive_offer(
        &self, from: DeviceId, mut send: SendStream, mut recv: RecvStream, id: u64, name: String,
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
            let incoming = Incoming { files: plans, done: done.clone(), cancel: cancel.clone(), results };
            self.state().incoming.insert((from, id), Arc::new(incoming));
            self.update(id, |t| t.begin(offsets.iter().sum()));
            self.start_meter();
            send_msg(&mut send, &OfferReply::Accept { offsets }).await?;

            let closed = send.stopped();
            tokio::pin!(closed);
            let mut paths = Vec::with_capacity(expected);
            while paths.len() < expected {
                tokio::select! {
                    r = finished.recv() => paths.push(r.expect("el emisor vive en `incoming`")?),
                    _ = &mut closed => return Err(Error::Lost),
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
        let Ok(Ok(head)) =
            tokio::time::timeout(Duration::from_secs(10), recv_msg::<FileHead>(&mut recv, 1024)).await
        else {
            return;
        };
        let incoming = self.state().incoming.get(&(from, head.transfer)).cloned();
        let Some(incoming) = incoming else { return };
        let Some(plan) = incoming.files.get(head.index as usize) else { return };
        if plan.claimed.swap(true, Relaxed) {
            return;
        }
        let res = tokio::select! {
            r = pull_file(&mut recv, plan, &incoming.done) => r,
            _ = incoming.cancel.cancelled() => {
                let _ = recv.stop(CANCELLED);
                return;
            }
        };
        let _ = incoming.results.send(res);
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

async fn push_file(conn: &Connection, head: FileHead, src: Source, offset: u64, done: &AtomicU64) -> Result<()> {
    let mut file = match src.local {
        Local::Path(path) => File::open(path).await?,
        Local::Open(open) => {
            File::from_std(tokio::task::spawn_blocking(open).await.map_err(|e| Error::Net(e.to_string()))??)
        }
    };
    let mut send = conn.open_uni().await?;
    send_msg(&mut send, &head).await?;
    let (mut hash, mut pos, mut buf) = (blake3::Hasher::new(), 0u64, vec![0; CHUNK]);
    while pos < src.offered.size {
        let want = (src.offered.size - pos).min(CHUNK as u64) as usize;
        let n = file.read(&mut buf[..want]).await?;
        if n == 0 {
            return Err(Error::Protocol(format!("{} cambió durante el envío", src.offered.path)));
        }
        hash.update(&buf[..n]);
        // Lo que el receptor ya tiene se lee para la huella, pero no se envía.
        let skip = offset.saturating_sub(pos).min(n as u64) as usize;
        send.write_all(&buf[skip..n]).await?;
        pos += n as u64;
        done.fetch_add(n as u64, Relaxed);
    }
    send.write_all(hash.finalize().as_bytes()).await?;
    send.finish()?;
    Ok(())
}

async fn pull_file(recv: &mut RecvStream, plan: &Plan, done: &AtomicU64) -> Result<PathBuf> {
    let mut file =
        File::options().read(true).write(true).create(true).truncate(false).open(&plan.partial).await?;
    let mut hash = blake3::Hasher::new();
    let mut pos = 0u64;
    let mut buf = vec![0; CHUNK];
    while pos < plan.offset {
        let want = (plan.offset - pos).min(CHUNK as u64) as usize;
        file.read_exact(&mut buf[..want]).await?;
        hash.update(&buf[..want]);
        pos += want as u64;
        done.fetch_add(want as u64, Relaxed);
    }
    file.set_len(plan.offset).await?;
    file.seek(std::io::SeekFrom::Start(plan.offset)).await?;

    while pos < plan.offered.size {
        let want = (plan.offered.size - pos).min(CHUNK as u64) as usize;
        let n = recv.read(&mut buf[..want]).await?.ok_or(Error::Lost)?;
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).await?;
        pos += n as u64;
        done.fetch_add(n as u64, Relaxed);
    }
    file.flush().await?;
    drop(file);
    let mut want = [0; 32];
    recv.read_exact(&mut want).await?;
    if hash.finalize() != want {
        let _ = tokio::fs::remove_file(&plan.partial).await;
        return Err(Error::Corrupt(plan.name.clone()));
    }
    let (tmp, dir, name) = (plan.partial.clone(), plan.dir.clone(), plan.name.clone());
    tokio::task::spawn_blocking(move || files::place(&tmp, &dir, &name))
        .await
        .map_err(|e| Error::Net(e.to_string()))?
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
