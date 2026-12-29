//! Pruebas extremo a extremo: motores reales hablando por QUIC en la máquina local.

use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

use tempfile::TempDir;

use crate::*;

struct Peer {
    nexo: Nexo,
    dir: TempDir,
    clip: Arc<FakeClipboard>,
}

impl Peer {
    fn downloads(&self) -> std::path::PathBuf {
        self.dir.path().join("descargas")
    }
    fn addr(&self) -> std::net::SocketAddr {
        ([127, 0, 0, 1], self.nexo.port()).into()
    }
}

#[derive(Default)]
struct FakeClipboard {
    inner: Mutex<(u64, Option<ClipContent>, bool)>,
}

impl FakeClipboard {
    fn copy(&self, content: ClipContent, concealed: bool) {
        let mut i = self.inner.lock().unwrap();
        *i = (i.0 + 1, Some(content), concealed);
    }
    fn text(&self) -> String {
        match &self.inner.lock().unwrap().1 {
            Some(ClipContent::Text { text }) => text.clone(),
            _ => String::new(),
        }
    }
}

impl Clipboard for FakeClipboard {
    fn change_count(&self) -> Option<u64> {
        Some(self.inner.lock().unwrap().0)
    }
    fn read(&self) -> ClipRead {
        match &*self.inner.lock().unwrap() {
            (_, _, true) => ClipRead::Concealed,
            (_, Some(c), _) => ClipRead::Content(c.clone()),
            _ => ClipRead::Empty,
        }
    }
    fn write(&self, content: &ClipContent) -> std::io::Result<()> {
        // Imita a Windows, que cambia los saltos de línea al guardar.
        let content = match content {
            ClipContent::Text { text } => ClipContent::text(text.replace('\n', "\r\n")),
            other => other.clone(),
        };
        self.copy(content, false);
        Ok(())
    }
}

/// Unos cascos sin multipunto: solo aceptan una conexión y no se dejan robar.
#[derive(Default)]
struct Air {
    holder: Mutex<Option<&'static str>>,
}

struct FakeAudio {
    me: &'static str,
    air: Arc<Air>,
    playing: Mutex<bool>,
    call: Mutex<bool>,
    broken: bool,
}

const MAC: &str = "AC:80:0A:11:22:33";

impl AudioRouter for FakeAudio {
    fn headsets(&self) -> std::io::Result<Vec<Headset>> {
        let connected = *self.air.holder.lock().unwrap() == Some(self.me);
        Ok(vec![Headset { address: MAC.into(), name: "WH-1000XM5".into(), connected, battery: Some(80), low_energy: false }])
    }
    fn connect(&self, _: &str) -> std::io::Result<()> {
        let mut h = self.air.holder.lock().unwrap();
        if self.broken || h.is_some_and(|h| h != self.me) {
            return Err(std::io::Error::other("página sin respuesta"));
        }
        *h = Some(self.me);
        Ok(())
    }
    fn disconnect(&self, _: &str) -> std::io::Result<()> {
        *self.air.holder.lock().unwrap() = None;
        Ok(())
    }
    fn playing(&self) -> bool {
        *self.playing.lock().unwrap()
    }
    fn in_call(&self) -> bool {
        *self.call.lock().unwrap()
    }
}

async fn peer(name: &str) -> Peer {
    peer_with(name, None, false).await
}

async fn peer_with(name: &str, audio: Option<Arc<FakeAudio>>, discovery: bool) -> Peer {
    peer_on(name, "", audio, discovery).await
}

async fn peer_on(name: &str, model: &str, audio: Option<Arc<FakeAudio>>, discovery: bool) -> Peer {
    let _ = tracing_subscriber::fmt().with_env_filter("nexo_core=debug").with_test_writer().try_init();
    let dir = tempfile::tempdir().unwrap();
    let clip = Arc::new(FakeClipboard::default());
    let options = Options {
        data_dir: dir.path().join("datos"),
        name: name.into(),
        downloads: dir.path().join("descargas"),
        port: 0,
        discovery,
    };
    let host = Host { model: model.into(), clipboard: Some(clip.clone()), audio: audio.map(|a| a as _), ..Default::default() };
    Peer { nexo: Nexo::start(options, host).await.unwrap(), dir, clip }
}

async fn until(what: &str, mut ok: impl FnMut() -> bool) {
    for _ in 0..500 {
        if ok() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no ocurrió: {what}");
}

fn pair_code(n: &Nexo) -> Option<(u64, String)> {
    n.snapshot().prompts.iter().find_map(|p| match &p.kind {
        PromptKind::Pair { code, .. } => Some((p.id, code.clone())),
        _ => None,
    })
}

async fn start_pairing(a: &Peer, b: &Peer) -> (tokio::task::JoinHandle<Result<DeviceId>>, u64, u64) {
    b.nexo.set_visibility(Visibility::Everyone);
    let (na, addr) = (a.nexo.clone(), b.addr());
    let task = tokio::spawn(async move { na.pair_with_address(addr).await });
    until("ambos ven un código", || pair_code(&a.nexo).is_some() && pair_code(&b.nexo).is_some()).await;
    let ((pa, ca), (pb, cb)) = (pair_code(&a.nexo).unwrap(), pair_code(&b.nexo).unwrap());
    assert_eq!(ca, cb, "el código debe coincidir en las dos pantallas");
    assert_eq!(ca.len(), 6);
    (task, pa, pb)
}

async fn pair(a: &Peer, b: &Peer) {
    pair_as(a, b, true, true).await;
}

/// Empareja diciendo en cada lado si el otro equipo es de la misma persona.
async fn pair_as(a: &Peer, b: &Peer, a_says: bool, b_says: bool) {
    let (task, pa, pb) = start_pairing(a, b).await;
    a.nexo.answer(pa, true, a_says);
    b.nexo.answer(pb, true, b_says);
    task.await.unwrap().unwrap();
    b.nexo.set_visibility(Visibility::Trusted);
    let online = |x: &Peer, y: &Peer| {
        let id = y.nexo.id();
        x.nexo.snapshot().devices.iter().any(|d| d.id == id && d.trusted && d.online)
    };
    let asking = |p: &Peer| !p.nexo.snapshot().prompts.is_empty();
    until("ambos conectados", || online(a, b) && online(b, a) && !asking(a) && !asking(b)).await;
}

fn transfer(n: &Nexo) -> TransferView {
    n.snapshot().transfers.first().cloned().expect("transferencia")
}

fn write(path: &Path, size: usize) -> Vec<u8> {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let data: Vec<u8> = (0..size).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
    std::fs::write(path, &data).unwrap();
    data
}

#[tokio::test(flavor = "multi_thread")]
async fn pairing_needs_both_people() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    let (task, pa, pb) = start_pairing(&a, &b).await;
    a.nexo.answer(pa, true, true);
    b.nexo.answer(pb, false, false);
    assert!(matches!(task.await.unwrap(), Err(Error::Declined)));
    for p in [&a, &b] {
        assert!(p.nexo.snapshot().devices.iter().all(|d| !d.trusted));
        assert!(p.nexo.snapshot().prompts.is_empty());
    }
    pair(&a, &b).await;
    assert_eq!(b.nexo.snapshot().devices[0].name, "Mac");
}

/// Los diez minutos de visibilidad pueden acabar con el código en pantalla.
#[tokio::test(flavor = "multi_thread")]
async fn closing_visibility_does_not_break_a_pairing_in_progress() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    let (task, pa, pb) = start_pairing(&a, &b).await;
    b.nexo.set_visibility(Visibility::Trusted);
    a.nexo.answer(pa, true, true);
    b.nexo.answer(pb, true, true);
    task.await.unwrap().unwrap();
    until("los dos confían", || [&a, &b].iter().all(|p| p.nexo.snapshot().devices.iter().any(|d| d.trusted))).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn strangers_cannot_reach_a_private_device() {
    let (a, b) = (peer("Extraño").await, peer("PC").await);
    let res = a.nexo.pair_with_address(b.addr()).await;
    assert!(res.is_err(), "{res:?}");
    assert!(b.nexo.snapshot().prompts.is_empty());
    assert!(b.nexo.snapshot().devices.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_known_device_reconnects_after_restart_without_mdns() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    a.nexo.shutdown();
    let id = a.nexo.id();
    let options = Options {
        data_dir: a.dir.path().join("datos"),
        name: "ignorado".into(),
        downloads: a.downloads(),
        port: 0,
        discovery: false,
    };
    let again = Nexo::start(options, Host::default()).await.unwrap();
    assert_eq!(again.id(), id);
    until("reconecta solo", || again.snapshot().devices.iter().any(|d| d.trusted && d.online)).await;
    assert_eq!(again.snapshot().me.name, "Mac");
}

/// Tras un corte de luz cambian los puertos: la dirección guardada ya no sirve.
#[tokio::test(flavor = "multi_thread")]
async fn both_restarting_at_once_reconnect_as_soon_as_they_see_each_other() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let mut again = Vec::new();
    for p in [&a, &b] {
        p.nexo.shutdown();
        let options = Options {
            data_dir: p.dir.path().join("datos"),
            name: String::new(),
            downloads: p.downloads(),
            port: 0,
            discovery: false,
        };
        again.push(Nexo::start(options, Host::default()).await.unwrap());
    }
    // Da tiempo a que ambas prueben la dirección antigua y fallen.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let found = |n: &Nexo| {
        crate::discovery::Found::Up(crate::discovery::Announcement {
            id: n.id(),
            name: None,
            platform: Platform::Unknown,
            form: Form::Laptop,
            addrs: vec![([127, 0, 0, 1], n.port()).into()],
        })
    };
    let start = std::time::Instant::now();
    again[0].on_found(found(&again[1]));
    again[1].on_found(found(&again[0]));
    until("reconectan", || again.iter().all(|n| n.snapshot().devices.iter().any(|d| d.online))).await;
    assert!(start.elapsed() < Duration::from_secs(2), "tardó {:?}", start.elapsed());
}

#[tokio::test(flavor = "multi_thread")]
async fn files_and_folders_arrive_intact() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let src = a.dir.path().join("origen");
    let photo = write(&src.join("foto.jpg"), 3_000_000);
    write(&src.join("vacio.txt"), 0);
    let deep = write(&src.join("viaje/día 1/vídeo.mov"), 9_000_001);
    write(&src.join("viaje/notas.txt"), 12);

    for round in ["", " (2)"] {
        let paths = vec![src.join("foto.jpg"), src.join("vacio.txt"), src.join("viaje")];
        a.nexo.send(b.nexo.id(), paths);
        until("termina", || transfer(&a.nexo).state.finished() && transfer(&b.nexo).state.finished()).await;
        let (out, inc) = (transfer(&a.nexo), transfer(&b.nexo));
        assert_eq!((out.state, inc.state), (TransferState::Done, TransferState::Done), "{out:?} {inc:?}");
        assert_eq!((inc.files, inc.done), (4, 12_000_013));
        assert_eq!(inc.paths.len(), 3, "{:?}", inc.paths);
        let d = b.downloads();
        assert_eq!(std::fs::read(d.join(format!("foto{round}.jpg"))).unwrap(), photo);
        assert_eq!(std::fs::read(d.join(format!("viaje{round}/día 1/vídeo.mov"))).unwrap(), deep);
        assert!(d.join(format!("vacio{round}.txt")).exists());
        assert!(!d.join(".nexo-partial").exists());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_interrupted_transfer_resumes_and_a_damaged_one_is_caught() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let file = a.dir.path().join("grande.bin");
    let data = write(&file, 40_000_000);

    // Simula un corte: el receptor conserva los primeros 25 MB.
    let meta = std::fs::metadata(&file).unwrap().modified().unwrap();
    let offered = crate::protocol::OfferedFile {
        path: "grande.bin".into(),
        size: data.len() as u64,
        modified: meta.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),
    };
    let partial = crate::files::partial_path(&b.downloads(), a.nexo.id(), &offered);
    std::fs::create_dir_all(partial.parent().unwrap()).unwrap();
    let mut damaged = data[..25_000_000].to_vec();
    damaged[1000] ^= 1;
    std::fs::write(&partial, &damaged).unwrap();

    let send = || async {
        a.nexo.send(b.nexo.id(), vec![file.clone()]);
        until("termina", || transfer(&a.nexo).state.finished() && transfer(&b.nexo).state.finished()).await;
        transfer(&a.nexo)
    };
    let bad = send().await;
    assert_eq!(bad.state, TransferState::Failed);
    assert!(bad.error.unwrap().contains("dañado"));
    assert!(!b.downloads().join("grande.bin").exists() && !partial.exists());

    std::fs::create_dir_all(partial.parent().unwrap()).unwrap();
    std::fs::write(&partial, &data[..25_000_000]).unwrap();
    assert_eq!(send().await.state, TransferState::Done);
    assert_eq!(std::fs::read(b.downloads().join("grande.bin")).unwrap(), data);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stranger_must_be_accepted_and_cancelling_leaves_nothing() {
    let (a, b) = (peer("Vecino").await, peer("PC").await);
    b.nexo.set_visibility(Visibility::Everyone);
    a.nexo.connect_address(b.addr()).await.unwrap();
    let file = a.dir.path().join("x.bin");
    write(&file, 1000);
    let asked = |b: &Peer| b.nexo.snapshot().prompts.first().map(|p| p.id);

    a.nexo.send(b.nexo.id(), vec![file.clone()]);
    until("pregunta", || asked(&b).is_some()).await;
    assert!(!b.nexo.snapshot().prompts[0].trusted);
    assert_eq!(b.nexo.snapshot().prompts[0].device_name, "Vecino");
    b.nexo.answer(asked(&b).unwrap(), false, false);
    until("rechazado", || transfer(&a.nexo).state == TransferState::Declined).await;

    let id = a.nexo.send(b.nexo.id(), vec![file.clone()]);
    until("pregunta", || asked(&b).is_some()).await;
    a.nexo.cancel(id);
    until("cancelado en ambos", || {
        transfer(&a.nexo).state == TransferState::Cancelled && transfer(&b.nexo).state == TransferState::Cancelled
    })
    .await;
    until("la pregunta desaparece", || asked(&b).is_none()).await;
    assert!(!b.downloads().join("x.bin").exists());

    // Un desconocido no puede tocar nada más, aunque sea visible.
    a.clip.copy(ClipContent::text("spam"), false);
    assert!(a.nexo.open_url(b.nexo.id(), "https://ejemplo.es").await.is_err());
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(b.clip.text(), "");
    // Y al cerrar la visibilidad se corta su conexión.
    b.nexo.set_visibility(Visibility::Trusted);
    until("fuera", || b.nexo.snapshot().devices.is_empty()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn content_lent_by_another_app_arrives_like_any_file() {
    let (a, b) = (peer("Móvil").await, peer("PC").await);
    pair(&a, &b).await;
    let photo: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7) as u8).collect();
    let (real, gone) = (a.dir.path().join("prestado"), a.dir.path().join("ya-no-está"));
    std::fs::write(&real, &photo).unwrap();
    let lend = |name: &str, path: &Path, size: usize| {
        let path = path.to_owned();
        Shared { name: name.into(), size: size as u64, modified: 0, open: Box::new(move || std::fs::File::open(path)) }
    };
    a.nexo.send_shared(b.nexo.id(), vec![lend("foto.jpg", &real, photo.len()), lend("Viaje/mar.jpg", &real, photo.len())]);
    until("llegan", || b.nexo.snapshot().transfers.iter().any(|t| t.state == TransferState::Done)).await;
    assert_eq!(std::fs::read(b.downloads().join("foto.jpg")).unwrap(), photo);
    assert_eq!(std::fs::read(b.downloads().join("Viaje/mar.jpg")).unwrap(), photo);

    // La otra app retira el archivo antes de que salga: se avisa y no queda nada a medias a la vista.
    let id = a.nexo.send_shared(b.nexo.id(), vec![lend("tarde.jpg", &gone, 10)]);
    until("falla", || a.nexo.snapshot().transfers.iter().any(|t| t.id == id && t.state == TransferState::Failed)).await;
    assert!(!b.downloads().join("tarde.jpg").exists());
    let shown = a.nexo.snapshot().transfers.into_iter().find(|t| t.id == id).unwrap().error.unwrap();
    assert!(shown.contains(&std::fs::File::open(&gone).unwrap_err().to_string()), "quien envía ve el motivo: {shown}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phone_shares_its_clipboard_only_when_asked() {
    let (a, b) = (peer("Móvil").await, peer("PC").await);
    pair(&a, &b).await;
    assert_eq!(a.nexo.share_clip(ClipContent::text("hola"), None).unwrap(), 1);
    until("llega", || b.clip.text() == "hola").await;
    // Pedirlo otra vez lo vuelve a mandar, aunque sea lo mismo.
    b.clip.copy(ClipContent::text("otra cosa"), true);
    assert_eq!(a.nexo.share_clip(ClipContent::text("hola"), Some(b.nexo.id())).unwrap(), 1);
    until("vuelve a llegar", || b.clip.text() == "hola").await;
    assert_eq!(a.nexo.share_clip(ClipContent::text("a nadie"), Some(a.nexo.id())).unwrap(), 0);
    assert!(a.nexo.share_clip(ClipContent::text(""), None).is_err());
    a.nexo.set_clipboard(false);
    assert!(a.nexo.share_clip(ClipContent::text("no"), None).is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_copied_just_after_a_restart_is_not_taken_for_old() {
    let (a, b) = (peer("Móvil").await, peer("PC").await);
    pair(&a, &b).await;
    for text in ["una", "dos", "tres"] {
        b.nexo.share_clip(ClipContent::text(text), None).unwrap();
    }
    a.nexo.shutdown();
    let options = Options {
        data_dir: a.dir.path().join("datos"),
        name: "Móvil".into(),
        downloads: a.downloads(),
        port: 0,
        discovery: false,
    };
    let again = Nexo::start(options, Host::default()).await.unwrap();
    until("reconecta", || again.snapshot().devices.iter().any(|d| d.trusted && d.online)).await;
    assert_eq!(again.share_clip(ClipContent::text("tras reiniciar"), None).unwrap(), 1);
    until("llega", || b.clip.text() == "tras reiniciar").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn clipboard_is_shared_without_echo() {
    let (a, b, c) = (peer("Mac").await, peer("PC").await, peer("Portátil").await);
    pair(&a, &b).await;
    pair(&a, &c).await;
    pair(&b, &c).await;

    a.clip.copy(ClipContent::text("hola\nmundo"), false);
    until("llega a todos", || b.clip.text() == "hola\r\nmundo" && c.clip.text() == "hola\r\nmundo").await;
    let counts = || [&a, &b, &c].map(|p| p.clip.inner.lock().unwrap().0);
    let before = counts();
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert_eq!(counts(), before, "nadie debe reescribir el portapapeles");

    b.clip.copy(ClipContent::text("segunda"), false);
    until("vuelve", || a.clip.text() == "segunda" && c.clip.text() == "segunda").await;

    b.clip.copy(ClipContent::text("contraseña"), true);
    tokio::time::sleep(Duration::from_millis(900)).await;
    assert_eq!(a.clip.text(), "segunda");
    assert!(b.nexo.snapshot().clips.iter().all(|c| c.text != "contraseña"));

    a.nexo.set_prefs(b.nexo.id(), DevicePrefs { clipboard: false, ..Default::default() }).unwrap();
    a.clip.copy(ClipContent::text("solo C"), false);
    until("llega a C", || c.clip.text() == "solo C").await;
    assert_eq!(b.clip.text(), "contraseña");
}

async fn audio_pair(broken_pc: bool) -> (Peer, Peer, Arc<FakeAudio>, Arc<FakeAudio>, Arc<Air>) {
    let air = Arc::new(Air { holder: Mutex::new(Some("mac")) });
    let audio = |me, broken| {
        Arc::new(FakeAudio { me, air: air.clone(), playing: Mutex::new(false), call: Mutex::new(false), broken })
    };
    let (mac, pc) = (audio("mac", false), audio("pc", broken_pc));
    let a = peer_with("Mac", Some(mac.clone()), false).await;
    let b = peer_with("PC", Some(pc.clone()), false).await;
    pair(&a, &b).await;
    until("B sabe quién los tiene", || b.nexo.snapshot().headsets.first().is_some_and(|h| h.on == Some(a.nexo.id()))).await;
    (a, b, mac, pc, air)
}

/// La numeración sale del reloj, y un reinicio puede llegar con el reloj atrasado.
#[tokio::test(flavor = "multi_thread")]
async fn a_restarted_peer_with_an_older_clock_is_still_heard() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let (id, name) = (b.nexo.id(), || a.nexo.snapshot().devices[0].name.clone());
    a.nexo.on_status(id, crate::protocol::Status { seq: u64::MAX, ..b.nexo.my_status() });
    b.nexo.shutdown();
    let options = Options {
        data_dir: b.dir.path().join("datos"),
        name: String::new(),
        downloads: b.downloads(),
        port: 0,
        discovery: false,
    };
    let again = Nexo::start(options, Host::default()).await.unwrap();
    until("reconectan", || again.snapshot().devices.iter().any(|d| d.online)).await;
    again.set_name("Torre");
    until("llega el nombre", || name() == "Torre").await;
}

/// Cada estado viaja por su propio flujo, así que pueden llegar desordenados.
#[tokio::test(flavor = "multi_thread")]
async fn a_late_status_never_replaces_a_newer_one() {
    let (a, b, _mac, _pc, _air) = audio_pair(false).await;
    let (from, on) = (b.nexo.id(), || a.nexo.snapshot().headsets[0].on);
    let before = b.nexo.my_status();
    b.nexo.take_headset(MAC).await.unwrap();
    until("A lo ve", || on() == Some(from)).await;
    a.nexo.on_status(from, before);
    assert_eq!(on(), Some(from), "un estado atrasado no debe deshacer el cambio");
}

#[tokio::test(flavor = "multi_thread")]
async fn headphones_move_on_request_but_never_during_a_call() {
    let (a, b, mac, _pc, air) = audio_pair(false).await;
    assert_eq!(b.nexo.snapshot().headsets[0].known.len(), 2);

    *mac.call.lock().unwrap() = true;
    let refused = b.nexo.take_headset(MAC).await.unwrap_err();
    assert!(refused.to_string().contains("llamada"), "{refused}");
    assert_eq!(*air.holder.lock().unwrap(), Some("mac"));

    *mac.call.lock().unwrap() = false;
    b.nexo.take_headset(MAC).await.unwrap();
    assert_eq!(*air.holder.lock().unwrap(), Some("pc"));
    until("A lo ve", || a.nexo.snapshot().headsets[0].on == Some(b.nexo.id())).await;

    // Y desde B se pueden devolver a A.
    b.nexo.move_headset(MAC, a.nexo.id()).await.unwrap();
    assert_eq!(*air.holder.lock().unwrap(), Some("mac"));
}

#[tokio::test(flavor = "multi_thread")]
async fn headphones_follow_the_sound() {
    let (a, b, mac, pc, air) = audio_pair(false).await;
    *mac.playing.lock().unwrap() = true;
    *pc.playing.lock().unwrap() = true;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(*air.holder.lock().unwrap(), Some("mac"), "no se roban mientras suena algo allí");

    *mac.playing.lock().unwrap() = false;
    *pc.playing.lock().unwrap() = false;
    tokio::time::sleep(Duration::from_millis(200)).await;
    *pc.playing.lock().unwrap() = true;
    until("los cascos siguen al sonido", || *air.holder.lock().unwrap() == Some("pc")).await;
    drop((a, b));
}

/// «No compartir» vale en todos los equipos: ni se ven, ni se piden, ni vienen solos con el sonido.
#[tokio::test(flavor = "multi_thread")]
async fn headphones_that_are_not_shared_disappear_everywhere_and_stay_put() {
    let (a, b, _mac, pc, air) = audio_pair(false).await;
    let seen = |p: &Peer| p.nexo.snapshot().headsets.len();
    let mine = |p: &Peer| p.nexo.snapshot().me.headsets[0].shared;
    a.nexo.share_headset(MAC, false);
    until("no se ven en ninguno", || seen(&a) == 0 && seen(&b) == 0 && !mine(&b)).await;
    // Se está con ellos puestos y aun así no salen: solo quedan en los ajustes, para poder volver atrás.
    assert!(!mine(&a));
    assert!(b.nexo.take_headset(MAC).await.is_err());
    *pc.playing.lock().unwrap() = true;
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(*air.holder.lock().unwrap(), Some("mac"));

    // Y también en los ajustes de un equipo que no los tiene emparejados.
    let c = peer("Móvil").await;
    pair(&a, &c).await;
    until("se puede volver atrás desde cualquiera", || {
        c.nexo.snapshot().me.headsets.first().is_some_and(|h| h.name == "WH-1000XM5" && !h.shared)
    }).await;

    // Se vuelve atrás desde el otro equipo, y otra vez se ven en los dos.
    *pc.playing.lock().unwrap() = false;
    b.nexo.share_headset(MAC, true);
    until("vuelven a los dos", || seen(&a) == 1 && seen(&b) == 1 && mine(&a)).await;
}

/// Quitarlo para un equipo lo quita en los dos lados, no solo en el que lo decide.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_that_does_not_take_turns_is_not_told_about_headphones() {
    let (a, b, _mac, _pc, _air) = audio_pair(false).await;
    let prefs = |headsets| DevicePrefs { headsets, ..Default::default() };
    a.nexo.set_prefs(b.nexo.id(), prefs(false)).unwrap();
    // En A no hay con quién turnarse. En B solo quedarían los suyos, y no los tiene puestos.
    until("se van de los dos", || a.nexo.snapshot().headsets.is_empty() && b.nexo.snapshot().headsets.is_empty()).await;
    assert!(b.nexo.take_headset(MAC).await.is_err());
    a.nexo.set_prefs(b.nexo.id(), prefs(true)).unwrap();
    until("vuelven", || b.nexo.snapshot().headsets.first().is_some_and(|h| h.known.len() == 2)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn headphones_go_back_if_the_move_fails() {
    let (_a, b, _mac, _pc, air) = audio_pair(true).await;
    assert!(b.nexo.take_headset(MAC).await.is_err());
    assert_eq!(*air.holder.lock().unwrap(), Some("mac"));
    assert!(!b.nexo.snapshot().headsets[0].moving);
}

#[tokio::test(flavor = "multi_thread")]
async fn each_device_is_drawn_as_what_it_is_until_someone_changes_it() {
    // El modelo se interpreta según el sistema en el que corre la prueba.
    let [(model_a, look_a), (model_b, look_b)] = if cfg!(target_os = "macos") {
        [("MacBook Air (13-inch, M4, 2025)", "macbook-air"), ("Mac mini (2024)", "mac-mini")]
    } else {
        [("LENOVO ThinkPad X1 Carbon Gen 11 21HMCTO1WW", "thinkpad"), ("Dell Inc. XPS XPS 13 9310", "dell-xps")]
    };
    let a = peer_on("Torre", model_a, None, false).await;
    let b = peer_on("Portátil", model_b, None, false).await;
    pair(&a, &b).await;
    let seen = |by: &Peer, who: &Peer| {
        let id = who.nexo.id();
        by.nexo.snapshot().devices.iter().find(|d| d.id == id).map(|d| (d.look.clone(), d.custom_look)).unwrap()
    };
    until("se conocen las familias", || seen(&b, &a).0 == look_a && seen(&a, &b).0 == look_b).await;

    // Lo que elijo para mi equipo lo ven los demás, salvo quien haya elegido otra cosa.
    a.nexo.set_look(a.nexo.id(), Some("torre-madera")).unwrap();
    assert!(a.nexo.snapshot().me.custom_look);
    until("llega el aspecto elegido", || seen(&b, &a) == ("torre-madera".into(), false)).await;
    b.nexo.set_look(a.nexo.id(), Some("razer-blade")).unwrap();
    assert_eq!(seen(&b, &a), ("razer-blade".into(), true));
    assert_eq!(a.nexo.snapshot().me.look, "torre-madera");
    b.nexo.set_look(a.nexo.id(), None).unwrap();
    assert_eq!(seen(&b, &a), ("torre-madera".into(), false));
    a.nexo.set_look(a.nexo.id(), None).unwrap();
    until("vuelve al detectado", || seen(&b, &a).0 == look_a).await;
    assert!(b.nexo.set_look("09".repeat(32).parse().unwrap(), None).is_err());
}

/// Los guardados coinciden a menudo: al emparejar, al cambiar de red, al tocar un ajuste.
#[tokio::test(flavor = "multi_thread")]
async fn saves_at_the_same_time_lose_nothing() {
    let a = peer("Ana").await;
    std::thread::scope(|s| {
        for t in 0..8 {
            let nexo = a.nexo.clone();
            s.spawn(move || (0..12).for_each(|i| nexo.set_headset_look(&format!("{t}-{i}"), Some("beats"))));
        }
    });
    let raw = std::fs::read(a.dir.path().join("datos/settings.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&raw).expect("el archivo está entero");
    assert_eq!(saved["headset_looks"].as_object().unwrap().len(), 96);
}

/// La ventana da órdenes desde su propio hilo, que no tiene runtime.
#[tokio::test(flavor = "multi_thread")]
async fn orders_work_from_any_thread() {
    let (a, b) = (peer("Ana").await, peer("Berta").await);
    pair(&a, &b).await;
    let (nexo, other) = (a.nexo.clone(), b.nexo.id());
    std::thread::spawn(move || {
        nexo.set_name("Ana María");
        nexo.set_look(nexo.id(), Some("thinkpad")).unwrap();
        nexo.set_look(other, Some("pixel")).unwrap();
        nexo.set_headset_look("AC:80:0A:11:22:33", Some("beats"));
        nexo.set_visibility(Visibility::Hidden);
        nexo.set_clipboard(false);
        nexo.set_follow_audio(false);
        nexo.set_prefs(other, DevicePrefs::default()).unwrap();
        nexo.answer(1, true, true);
        nexo.cancel(1);
        nexo.clear_transfers();
        nexo.clear_clips();
    })
    .join()
    .expect("ninguna orden depende del hilo");
    let id = a.nexo.id();
    let renamed = || b.nexo.snapshot().devices.iter().any(|d| d.id == id && d.name == "Ana María" && d.look == "thinkpad");
    until("el otro equipo se entera", renamed).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn forgetting_works_on_both_sides() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    a.nexo.forget(b.nexo.id()).await.unwrap();
    until("ambos olvidan", || {
        a.nexo.snapshot().devices.is_empty() && b.nexo.snapshot().devices.iter().all(|d| !d.trusted)
    })
    .await;
    assert!(a.nexo.open_url(b.nexo.id(), "https://ejemplo.es").await.is_err());
}

/// Lo que ha salido por QUIC hacia `to`, archivos o no.
fn by_quic(from: &Peer, to: &Peer) -> u64 {
    from.nexo.state().open_links(to.nexo.id()).iter().map(|c| c.stats().udp_tx.bytes).sum()
}

/// Como si `from` ya hubiera encontrado cerrada la puerta TCP de `to`.
fn no_tcp(from: &Peer, to: &Peer) {
    from.nexo.state().shut.insert(to.nexo.id(), std::time::Instant::now());
}

async fn send_all(from: &Peer, to: &Peer, paths: Vec<std::path::PathBuf>) {
    let id = from.nexo.send(to.nexo.id(), paths);
    let state = || from.nexo.snapshot().transfers.into_iter().find(|t| t.id == id).unwrap().state;
    until("termina", || state().finished()).await;
    assert_eq!(state(), TransferState::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn at_home_files_go_by_tcp_whoever_called_first() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    for (from, to) in [(&a, &b), (&b, &a)] {
        let dir = from.dir.path().join("viaje");
        let sizes = [12_000_000, 0, 700_000, 1, 3_000_000, 90, 600_000, 524_288];
        let files: Vec<_> =
            sizes.iter().enumerate().map(|(i, &n)| write(&dir.join(format!("{i}.bin")), n)).collect();
        send_all(from, to, vec![dir]).await;
        for (i, data) in files.iter().enumerate() {
            assert!(std::fs::read(to.downloads().join(format!("viaje/{i}.bin"))).unwrap() == *data, "archivo {i}");
        }
        assert!(by_quic(from, to) < 1_000_000, "por QUIC solo va el control");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn if_tcp_is_blocked_files_go_by_quic() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let conn = a.nexo.state().link(b.nexo.id()).unwrap();
    // Uno que descuelga y no contesta, que es lo que parece un cortafuegos, y uno donde no hay nadie.
    let mut mute = Some(std::net::TcpListener::bind((HOME, 0)).unwrap());
    let port = mute.as_ref().unwrap().local_addr().unwrap().port();
    for _ in 0..2 {
        let t = std::time::Instant::now();
        assert!(a.nexo.enter(&conn, b.nexo.id(), port).await.is_none());
        assert!(t.elapsed() < Duration::from_secs(3), "no se espera de más");
        assert!(a.nexo.state().shut.remove(&b.nexo.id()).is_some(), "se recuerda");
        mute.take();
    }
    no_tcp(&a, &b);
    let file = a.dir.path().join("x.bin");
    let data = write(&file, 5_000_000);
    send_all(&a, &b, vec![file]).await;
    assert!(std::fs::read(b.downloads().join("x.bin")).unwrap() == data);
    assert!(by_quic(&a, &b) > 5_000_000);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_tcp_door_opens_only_to_who_made_the_offer() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (a, b, c) = (peer("Mac").await, peer("PC").await, peer("Vecino").await);
    pair(&a, &b).await;
    a.nexo.set_visibility(Visibility::Everyone);
    c.nexo.connect_address(a.addr()).await.unwrap();
    let link = |from: &Peer, to: &Peer| from.nexo.state().link(to.nexo.id()).unwrap();
    let (ab, ba, ca) = (link(&a, &b), link(&b, &a), link(&c, &a));
    let door = a.nexo.0.transport.open_door(&ab, b.nexo.id()).await.unwrap();
    let port = door.port().unwrap();
    let hall = async { door.admit(door.knock().await.unwrap()).await };

    // El vecino llega al puerto, pero no pasa.
    let (line, _) = tokio::join!(hall, c.nexo.enter(&ca, a.nexo.id(), port));
    assert!(line.is_err());
    // Quien entra también comprueba que la puerta es de quien cree.
    let hall = async { door.admit(door.knock().await.unwrap()).await };
    let (_, line) = tokio::join!(hall, b.nexo.enter(&ba, c.nexo.id(), port));
    assert!(line.is_none());
    let hall = async { door.admit(door.knock().await.unwrap()).await };
    let (inside, outside) = tokio::join!(hall, b.nexo.enter(&ba, a.nexo.id(), port));
    let (mut inside, mut outside) = (inside.unwrap(), outside.unwrap());
    outside.write_all(b"hola").await.unwrap();
    outside.flush().await.unwrap();
    let mut said = [0; 4];
    inside.read_exact(&mut said).await.unwrap();
    assert_eq!(&said, b"hola");
}

#[tokio::test(flavor = "multi_thread")]
async fn by_tcp_a_cut_can_be_resumed_and_cancelling_leaves_nothing() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let file = a.dir.path().join("vídeo.mov");
    std::fs::File::create(&file).unwrap().set_len(1 << 30).unwrap();
    let partial = b.downloads().join(".nexo-partial");
    let last = |p: &Peer| p.nexo.snapshot().transfers.last().cloned().unwrap();
    let under_way = || b.nexo.snapshot().transfers.last().is_some_and(|t| t.state == TransferState::Active && t.done > 5_000_000);

    let id = a.nexo.send(b.nexo.id(), vec![file.clone()]);
    until("en marcha", under_way).await;
    a.nexo.cancel(id);
    until("cancelado en ambos", || [&a, &b].iter().all(|p| last(p).state == TransferState::Cancelled)).await;
    until("no queda nada", || !partial.exists()).await;

    a.nexo.clear_transfers();
    b.nexo.clear_transfers();
    a.nexo.send(b.nexo.id(), vec![file.clone()]);
    until("en marcha", under_way).await;
    assert!(by_quic(&a, &b) < 1_000_000);
    for c in a.nexo.state().open_links(b.nexo.id()) {
        c.close(quinn::VarInt::from_u32(0), b"corte");
    }
    until("se nota en ambos", || [&a, &b].iter().all(|p| last(p).state == TransferState::Failed)).await;
    let kept = std::fs::read_dir(&partial).unwrap().next().unwrap().unwrap().metadata().unwrap().len();
    assert!(kept > 1_000_000, "lo que llegó se guarda para seguir: {kept}");
}

/// Rendimiento en bucle local: `cargo test --release -p nexo-core -- --ignored --nocapture`.
#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn throughput() {
    let (a, b) = (peer("Mac").await, peer("PC").await);
    pair(&a, &b).await;
    let file = a.dir.path().join("2gb.bin");
    write(&file, 2_000_000_000);
    for by in ["TCP", "QUIC"] {
        if by == "QUIC" {
            no_tcp(&a, &b);
        }
        let t = std::time::Instant::now();
        let id = a.nexo.send(b.nexo.id(), vec![file.clone()]);
        let state = || a.nexo.snapshot().transfers.into_iter().find(|t| t.id == id).unwrap().state;
        while !state().finished() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(state(), TransferState::Done);
        println!("{by}: {:.0} MB/s", 2000.0 / t.elapsed().as_secs_f64());
        std::fs::remove_file(b.downloads().join("2gb.bin")).unwrap();
    }
}

// ---- Familia ----------------------------------------------------------------

/// Nombres de los equipos de confianza que están en línea, en orden alfabético.
fn family_online(n: &Nexo) -> Vec<String> {
    let mut names: Vec<_> =
        n.snapshot().devices.into_iter().filter(|d| d.trusted && d.family && d.online).map(|d| d.name).collect();
    names.sort();
    names
}

async fn restart(p: &Peer) -> Nexo {
    let options = Options {
        data_dir: p.dir.path().join("datos"),
        name: String::new(),
        downloads: p.downloads(),
        port: 0,
        discovery: false,
    };
    Nexo::start(options, Host::default()).await.unwrap()
}

/// Móvil y tableta ya emparejados; el Mac entra con un solo código. El portátil de Lucía es solo del móvil.
#[tokio::test(flavor = "multi_thread")]
async fn one_code_pairs_the_new_device_with_the_whole_family() {
    let (phone, tablet) = (peer("Móvil").await, peer("Tableta").await);
    let (mac, guest) = (peer("Mac").await, peer("Portátil de Lucía").await);
    pair(&phone, &tablet).await;
    // Basta con que uno de los dos diga que no es suyo.
    pair_as(&phone, &guest, false, true).await;
    let mut told = tablet.nexo.events();
    pair(&mac, &phone).await;

    until("todos con todos", || {
        family_online(&phone.nexo) == ["Mac", "Tableta"]
            && family_online(&tablet.nexo) == ["Mac", "Móvil"]
            && family_online(&mac.nexo) == ["Móvil", "Tableta"]
    })
    .await;
    match told.recv().await.unwrap() {
        Event::Joined { name, by } => assert_eq!((name.as_str(), by.as_str()), ("Mac", "Móvil")),
        other => panic!("{other:?}"),
    }
    assert!(mac.nexo.snapshot().me.family && !guest.nexo.snapshot().me.family);

    mac.clip.copy(ClipContent::text("para los dos"), false);
    until("llega a los dos", || phone.clip.text() == "para los dos" && tablet.clip.text() == "para los dos").await;

    let lucia = phone.nexo.snapshot().devices.into_iter().find(|d| d.name.contains("Lucía")).unwrap();
    assert!(lucia.trusted && !lucia.family);
    assert_eq!(lucia.prefs, DevicePrefs { clipboard: false, auto_accept: false, headsets: false });
    assert_eq!(guest.nexo.snapshot().devices.len(), 1, "Lucía no ve los demás equipos");
    assert!(guest.clip.text().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_a_device_removes_it_everywhere_even_from_those_who_were_away() {
    let (a, b, c) = (peer("A").await, peer("B").await, peer("C").await);
    pair(&a, &b).await;
    pair(&a, &c).await;
    until("tres", || [&a, &b, &c].iter().all(|p| family_online(&p.nexo).len() == 2)).await;

    // C está apagado cuando A quita a B.
    c.nexo.shutdown();
    let mut told = b.nexo.events();
    a.nexo.forget(b.nexo.id()).await.unwrap();
    until("B se queda solo", || b.nexo.snapshot().devices.is_empty() && !b.nexo.snapshot().me.family).await;
    loop {
        if let Event::Removed { by } = told.recv().await.unwrap() {
            assert_eq!(by, "A");
            break;
        }
    }
    let c2 = restart(&c).await;
    assert_eq!(c2.snapshot().devices.len(), 2, "aún no lo sabe");
    until("C se entera", || c2.snapshot().devices.iter().map(|d| d.name.as_str()).eq(["A"])).await;

    // Y puede volver, por medio de cualquiera.
    let (nb, addr) = (b.nexo.clone(), ([127, 0, 0, 1], c2.port()).into());
    c2.set_visibility(Visibility::Everyone);
    let task = tokio::spawn(async move { nb.pair_with_address(addr).await });
    until("código", || pair_code(&b.nexo).is_some() && pair_code(&c2).is_some()).await;
    for n in [&b.nexo, &c2] {
        n.answer(pair_code(n).unwrap().0, true, true);
    }
    task.await.unwrap().unwrap();
    until("otra vez tres", || [&a.nexo, &b.nexo, &c2].iter().all(|n| family_online(n).len() == 2)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_removed_while_it_was_off_finds_out_when_it_returns() {
    let (a, b, c) = (peer("A").await, peer("B").await, peer("C").await);
    pair(&a, &b).await;
    pair(&a, &c).await;
    until("tres", || [&a, &b, &c].iter().all(|p| family_online(&p.nexo).len() == 2)).await;
    b.nexo.shutdown();
    until("A lo ve apagado", || family_online(&a.nexo) == ["C"]).await;
    a.nexo.forget(b.nexo.id()).await.unwrap();
    until("C también lo quita", || c.nexo.snapshot().devices.len() == 1).await;
    let back = restart(&b).await;
    until("B se da por enterado", || back.snapshot().devices.is_empty()).await;
    assert_eq!((a.nexo.snapshot().devices.len(), c.nexo.snapshot().devices.len()), (1, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_can_leave_and_a_guest_can_become_family() {
    let (a, b, c) = (peer("A").await, peer("B").await, peer("C").await);
    pair(&a, &b).await;
    pair_as(&a, &c, true, false).await;
    assert_eq!(family_online(&a.nexo), ["B"]);

    // Ya emparejado, no hace falta estar visible para todos.
    let (na, id) = (a.nexo.clone(), c.nexo.id());
    let task = tokio::spawn(async move { na.pair(id).await });
    until("código", || pair_code(&a.nexo).is_some() && pair_code(&c.nexo).is_some()).await;
    for p in [&a, &c] {
        p.nexo.answer(pair_code(&p.nexo).unwrap().0, true, true);
    }
    task.await.unwrap().unwrap();
    until("tres", || [&a, &b, &c].iter().all(|p| family_online(&p.nexo).len() == 2)).await;
    assert!(c.nexo.snapshot().devices.iter().all(|d| d.prefs == DevicePrefs::default()));

    b.nexo.forget(b.nexo.id()).await.unwrap();
    until("B se va y los demás siguen", || {
        b.nexo.snapshot().devices.is_empty() && family_online(&a.nexo) == ["C"] && family_online(&c.nexo) == ["A"]
    })
    .await;
}

/// Una app anterior a las familias sigue pudiendo emparejarse.
#[test]
fn messages_from_older_versions_are_understood() {
    #[derive(serde::Serialize)]
    enum Old {
        Pair { commit: [u8; 32], name: String, platform: Platform, form: Form },
    }
    let old = Old::Pair { commit: [7; 32], name: "PC".into(), platform: Platform::Windows, form: Form::Desktop };
    let raw = rmp_serde::to_vec_named(&old).unwrap();
    match rmp_serde::from_slice(&raw).unwrap() {
        crate::protocol::Request::Pair { name, family, .. } => assert_eq!((name.as_str(), family), ("PC", false)),
        other => panic!("{other:?}"),
    }
}

// ---- Redes -------------------------------------------------------------------

const HOME: std::net::IpAddr = std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1));

/// `::1` es la otra dirección local que tienen todos los sistemas. Mac no tiene 127.0.0.2, que sirve donde no hay IPv6.
fn tunnel() -> std::net::IpAddr {
    let six = std::net::Ipv6Addr::LOCALHOST;
    if std::net::UdpSocket::bind((six, 0)).is_ok() { six.into() } else { std::net::Ipv4Addr::new(127, 0, 0, 2).into() }
}

/// 127.0.0.1 hace de red de casa y [`tunnel`], de Tailscale. Cada una se enciende y se apaga.
struct FakeNet {
    home: std::sync::atomic::AtomicBool,
    tunnel: std::sync::atomic::AtomicBool,
}

impl FakeNet {
    fn new(home: bool, tunnel: bool) -> Arc<Self> {
        Arc::new(Self { home: home.into(), tunnel: tunnel.into() })
    }
    fn set(&self, home: bool, tunnel: bool) {
        self.home.store(home, std::sync::atomic::Ordering::SeqCst);
        self.tunnel.store(tunnel, std::sync::atomic::Ordering::SeqCst);
    }
    fn on(&self, ip: std::net::IpAddr) -> bool {
        let flag = if ip == HOME { &self.home } else { &self.tunnel };
        (ip == HOME || ip == tunnel()) && flag.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Network for FakeNet {
    fn interfaces(&self) -> Vec<Interface> {
        let all = [(HOME, Kind::Lan), (tunnel(), Kind::Tailscale)];
        all.into_iter().filter(|(ip, _)| self.on(*ip)).map(|(ip, kind)| Interface { ip, prefix: 128, kind }).collect()
    }
    fn source(&self, to: std::net::SocketAddr) -> Option<std::net::IpAddr> {
        let ip = to.ip().to_canonical();
        self.on(ip).then_some(ip)
    }
    fn barred(&self, _: &Interface) -> bool {
        false
    }
}

async fn peer_in(name: &str, net: &Arc<FakeNet>, audio: Option<Arc<FakeAudio>>) -> Peer {
    let dir = tempfile::tempdir().unwrap();
    let clip = Arc::new(FakeClipboard::default());
    let options = Options {
        data_dir: dir.path().join("datos"),
        name: name.into(),
        downloads: dir.path().join("descargas"),
        port: 0,
        discovery: false,
    };
    let host = Host {
        clipboard: Some(clip.clone()),
        audio: audio.map(|a| a as _),
        network: Some(net.clone()),
        ..Default::default()
    };
    Peer { nexo: Nexo::start(options, host).await.unwrap(), dir, clip }
}

fn move_to(peers: &[&Peer], net: &FakeNet, home: bool, tunnel: bool) {
    net.set(home, tunnel);
    peers.iter().for_each(|p| p.nexo.network_changed());
}

/// Por dónde va cada uno de los equipos en línea; `None` es la red local.
fn vias(p: &Peer) -> Vec<Option<Via>> {
    p.nexo.snapshot().devices.iter().filter(|d| d.trusted && d.online).map(|d| d.via).collect()
}

fn saved(p: &Peer) -> String {
    std::fs::read_to_string(p.dir.path().join("datos/settings.json")).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn paired_at_home_they_meet_again_through_the_tunnel_and_come_back() {
    let net = FakeNet::new(true, true);
    let (a, b) = (peer_in("Torre", &net, None).await, peer_in("Portátil", &net, None).await);
    let both = [&a, &b];
    pair(&a, &b).await;
    until("en casa, por la red local", || both.iter().all(|p| vias(p) == [None])).await;

    move_to(&both, &net, false, true);
    until("fuera, por Tailscale", || both.iter().all(|p| vias(p) == [Some(Via::Tailscale)])).await;
    a.clip.copy(ClipContent::text("desde fuera"), false);
    until("llega lo copiado", || b.clip.text() == "desde fuera").await;

    // Un envío empezado fuera termina aunque se llegue a casa a la mitad.
    let file = a.dir.path().join("grande.bin");
    let data = write(&file, 40 << 20);
    a.nexo.send(b.nexo.id(), vec![file]);
    until("ha empezado", || transfer(&a.nexo).done > 0).await;
    move_to(&both, &net, true, true);
    until("en casa otra vez", || both.iter().all(|p| vias(p) == [None])).await;
    until("termina", || transfer(&a.nexo).state == TransferState::Done).await;
    assert!(std::fs::read(b.downloads().join("grande.bin")).unwrap() == data);

    // Y la conexión de fuera acaba cerrándose sola, sin que se note.
    let id = b.nexo.id();
    until("se retiran las que sobran", || a.nexo.state().open_links(id).len() == 1).await;
    assert!(both.iter().all(|p| vias(p) == [None]));
}

/// La dirección del túnel no se ha usado nunca: solo la conocen porque se la han contado.
#[tokio::test(flavor = "multi_thread")]
async fn addresses_are_told_to_the_family_and_to_nobody_else() {
    let net = FakeNet::new(true, true);
    let (phone, tower) = (peer_in("Móvil", &net, None).await, peer_in("Torre", &net, None).await);
    let (mac, guest) = (peer_in("Mac", &net, None).await, peer_in("Portátil de Lucía", &net, None).await);
    pair(&phone, &tower).await;
    pair_as(&phone, &guest, false, true).await;
    pair(&mac, &phone).await;
    let mine = [&phone, &tower, &mac];
    until("los tres", || mine.iter().all(|p| family_online(&p.nexo).len() == 2)).await;

    let tunnel_of = |p: &Peer| std::net::SocketAddr::new(tunnel(), p.nexo.port()).to_string();
    until("cada uno sabe dónde están los otros dos", || {
        mine.iter().all(|p| mine.iter().filter(|o| o.nexo.id() != p.nexo.id()).all(|o| saved(p).contains(&tunnel_of(o))))
    })
    .await;
    let lucia = saved(&guest);
    assert!(mine.iter().all(|p| !lucia.contains(&tunnel_of(p))), "a Lucía no se le cuenta ninguna");
    assert!(mine.iter().all(|p| !saved(p).contains(&tunnel_of(&guest))));

    // Fuera de casa, Lucía desaparece y los propios siguen.
    let all = [&phone, &tower, &mac, &guest];
    move_to(&all, &net, false, true);
    // En una red de verdad se cortaría sola: aquí las dos son el mismo equipo.
    tokio::time::sleep(Duration::from_millis(300)).await;
    guest.nexo.state().open_links(phone.nexo.id()).iter().for_each(|c| c.close(0u8.into(), b""));
    until("los propios siguen", || mine.iter().all(|p| vias(p) == [Some(Via::Tailscale); 2])).await;
    assert!(vias(&guest).is_empty());
}

/// Alguien ocupa la dirección que tenía un equipo propio: contesta, pero no puede demostrar que lo sea.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_answers_at_a_known_address_must_prove_who_it_is() {
    let net = FakeNet::new(true, true);
    let (a, b) = (peer_in("Torre", &net, None).await, peer_in("Portátil", &net, None).await);
    let thief = peer_in("Portátil", &net, None).await;
    thief.nexo.set_visibility(Visibility::Everyone);
    pair(&a, &b).await;
    b.nexo.shutdown();
    until("se ha ido", || vias(&a).is_empty()).await;
    let spot = |ip| crate::network::Spot { addr: (ip, thief.nexo.port()).into(), tunnel: ip == tunnel() };
    {
        let mut s = a.nexo.state();
        let t = s.settings.trusted.get_mut(&b.nexo.id()).unwrap();
        (t.last_addr, t.far_addr) = (Some(spot(HOME).addr), Some(spot(tunnel()).addr));
        t.spots = vec![spot(HOME), spot(tunnel())];
    }
    assert!(a.nexo.connect(b.nexo.id()).await.is_err());
    a.clip.copy(ClipContent::text("secreto"), false);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert!(vias(&a).is_empty() && thief.clip.text().is_empty());
    assert!(thief.nexo.snapshot().devices.is_empty(), "ni siquiera sabe quién ha llamado");
}

/// Con las direcciones de verdad de esta máquina, y no con las del bucle local: cada sistema contesta a su manera cuando
/// tiene varias.
#[tokio::test(flavor = "multi_thread")]
async fn answers_at_every_address_it_tells() {
    let system = crate::network::System;
    let ips: Vec<_> = system.interfaces().into_iter().map(|i| i.ip).filter(|ip| ip.is_ipv4() && !ip.is_loopback()).collect();
    assert!(!ips.is_empty() || std::env::var_os("CI").is_none(), "sin red no se comprueba nada");
    for ip in ips {
        let (a, b) = (peer("Torre").await, peer("Portátil").await);
        a.nexo.set_visibility(Visibility::Everyone);
        let found = b.nexo.connect_address((ip, a.nexo.port()).into()).await;
        assert_eq!(found.unwrap_or_else(|e| panic!("{ip}: {e}")), a.nexo.id());
        let link = b.nexo.state().open_links(a.nexo.id()).pop().unwrap();
        assert_eq!(link.remote_address().ip().to_canonical(), ip);
    }
}

/// Estar en el mismo Tailscale no abre ninguna puerta.
#[tokio::test(flavor = "multi_thread")]
async fn a_shared_tunnel_gives_no_access() {
    let net = FakeNet::new(false, true);
    let (a, stranger) = (peer_in("Torre", &net, None).await, peer_in("Vecino", &net, None).await);
    let door = (tunnel(), a.nexo.port()).into();
    assert!(stranger.nexo.pair_with_address(door).await.is_err());
    assert!(a.nexo.snapshot().prompts.is_empty() && a.nexo.snapshot().devices.is_empty());
}

/// Un equipo propio con la app modificada intenta que los demás llamen a un servidor de fuera.
#[tokio::test(flavor = "multi_thread")]
async fn a_liar_cannot_point_the_others_outside() {
    let net = FakeNet::new(true, false);
    let (a, liar) = (peer_in("Torre", &net, None).await, peer_in("Mentiroso", &net, None).await);
    pair(&a, &liar).await;
    let evil: Vec<_> = ["8.8.8.8:443", "224.0.0.1:5353", "10.0.0.9:47821"]
        .map(|x| crate::network::Spot { addr: x.parse().unwrap(), tunnel: false })
        .into();
    {
        let mut s = liar.nexo.state();
        (s.spots, s.spots_at) = (evil, u64::MAX);
    }
    liar.nexo.spread_family(None);
    until("solo se cree la privada", || saved(&a).contains("10.0.0.9")).await;
    assert!(!saved(&a).contains("8.8.8.8") && !saved(&a).contains("224.0.0.1"));
}

#[tokio::test(flavor = "multi_thread")]
async fn away_from_home_headphones_stay_and_heavy_pictures_wait_to_be_asked() {
    let air = Arc::new(Air { holder: Mutex::new(Some("mac")) });
    let audio = |me| Arc::new(FakeAudio { me, air: air.clone(), playing: false.into(), call: false.into(), broken: false });
    let net = FakeNet::new(true, true);
    let (on_mac, on_pc) = (audio("mac"), audio("pc"));
    let mac = peer_in("Mac", &net, Some(on_mac)).await;
    let pc = peer_in("PC", &net, Some(on_pc.clone())).await;
    pair(&mac, &pc).await;
    until("se ven los cascos", || pc.nexo.snapshot().headsets.first().is_some_and(|h| h.known.len() == 2)).await;

    move_to(&[&mac, &pc], &net, false, true);
    until("fuera", || [&mac, &pc].iter().all(|p| vias(p) == [Some(Via::Tailscale)])).await;
    let h = pc.nexo.snapshot().headsets[0].clone();
    assert_eq!((h.on, h.known), (Some(mac.nexo.id()), vec![pc.nexo.id()]));
    assert!(matches!(pc.nexo.take_headset(MAC).await, Err(Error::TooFar(_))));
    assert!(matches!(mac.nexo.move_headset(MAC, pc.nexo.id()).await, Err(Error::TooFar(_))));
    *on_pc.playing.lock().unwrap() = true;
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(*air.holder.lock().unwrap(), Some("mac"), "tampoco los sigue el sonido");

    let picture = |kb: usize, n: u8| ClipContent::Image { width: 9, height: 9, png: vec![n; kb << 10] };
    let got = |n: u8| matches!(&mac.clip.inner.lock().unwrap().1, Some(ClipContent::Image { png, .. }) if png[0] == n);
    pc.clip.copy(picture(100, 1), false);
    until("la ligera sale sola", || got(1)).await;
    pc.clip.copy(picture(3000, 2), false);
    until("la pesada se queda", || pc.nexo.snapshot().clips.len() == 2).await;
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(got(1));
    assert_eq!(pc.nexo.share_clip(picture(3000, 3), None).unwrap(), 1);
    until("pedida a propósito, sí", || got(3)).await;
}
