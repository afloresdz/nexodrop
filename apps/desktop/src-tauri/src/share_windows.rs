//! NexoDrop en el menú Compartir de Windows.
//!
//! Windows solo admite ahí a quien tiene un paquete firmado por alguien en quien confía el equipo. El nuestro va con la app y no lleva
//! programa dentro: dice dónde está. Confiar en su certificado pide permiso de administrador, así que un segundo proceso, con ese permiso y
//! nada más que hacer, lo pone, espera a que el paquete quede instalado y lo quita.

use std::{
    io,
    os::windows::ffi::OsStrExt,
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime},
};

use windows::{
    ApplicationModel::{
        Activation::{ActivationKind, ShareTargetActivatedEventArgs},
        AppInstance,
        DataTransfer::{DataPackageView, StandardDataFormats},
    },
    Foundation::Uri,
    Management::Deployment::{AddPackageOptions, PackageManager},
    Storage::Streams::{Buffer, DataReader, InputStreamOptions},
    Win32::{
        Foundation::{APPMODEL_ERROR_NO_PACKAGE, CloseHandle, ERROR_CANCELLED, WAIT_TIMEOUT},
        Security::Cryptography::{
            CERT_OPEN_STORE_FLAGS, CERT_STORE_ADD_REPLACE_EXISTING, CERT_STORE_PROV_SYSTEM_W, CERT_SYSTEM_STORE_LOCAL_MACHINE_ID, CERT_SYSTEM_STORE_LOCATION_SHIFT,
            CertAddEncodedCertificateToStore, CertCloseStore, CertDeleteCertificateFromStore, CertOpenStore, X509_ASN_ENCODING,
        },
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::{Threading::WaitForSingleObject, WinRT::{RO_INIT_MULTITHREADED, RoInitialize}},
        UI::{
            Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow, SW_HIDE},
        },
    },
    core::{HSTRING, Interface, PCWSTR, w},
};

use super::*;

/// El nombre del paquete y una huella de su firmante, `CN=NexoDrop`.
const FAMILY: &str = "NexoDrop.Compartir_sa4yhf0apkv8r";
const TRUST: &str = "--confiar";
/// Lo usa también el desinstalador.
const LEAVE: &str = "--salir-de-compartir";
const PATIENCE: Duration = Duration::from_secs(60);

/// Encargos que no son abrir la app. Devuelve si había uno.
pub fn errand() -> bool {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == TRUST) {
        if let Err(e) = trust_for_a_moment() {
            tracing::error!("no se puede confiar en el paquete: {e}");
        }
        return true;
    }
    if args.iter().any(|a| a == LEAVE) {
        let _ = set(false);
        return true;
    }
    // Quien viene del menú Compartir tiene la identidad del paquete; la app de siempre, no.
    let mut len = 0;
    // SAFETY: sin sitio donde escribir solo dice si hay paquete.
    if unsafe { GetCurrentPackageFullName(&mut len, None) } == APPMODEL_ERROR_NO_PACKAGE || args.iter().any(|a| a == INBOX) {
        return false;
    }
    if let Err(e) = collect() {
        tracing::error!("no se puede recoger lo compartido: {e}");
    }
    true
}

/// Recoge lo que dan y se lo pasa a la app, que puede estar ya abierta.
fn collect() -> io::Result<()> {
    // SAFETY: es el primer uso de WinRT en este proceso, que no hace nada más.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let args = AppInstance::GetActivatedEventArgs()?;
    if args.Kind()? != ActivationKind::ShareTarget {
        return Ok(());
    }
    let share = args.cast::<ShareTargetActivatedEventArgs>()?.ShareOperation()?;
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?).join("app.nexo.desktop").join("compartir");
    fs::create_dir_all(&dir)?;
    clean(&dir);
    let read = read(&share.Data()?, &dir);
    // Quien comparte puede seguir con lo suyo, haya ido bien o mal.
    share.ReportCompleted()?;
    let Some(content) = read? else { return Ok(()) };
    let when = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis();
    let (half, note) = (dir.join(format!("{when:015}.parte")), dir.join(format!("{when:015}.json")));
    fs::write(&half, serde_json::to_vec(&content)?)?;
    fs::rename(half, note)?;
    // La persona acaba de pulsar aquí: ese turno para ponerse delante es ahora de la app.
    // SAFETY: no toca memoria.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    Command::new(std::env::current_exe()?).arg(INBOX).spawn().map(drop)
}

fn read(data: &DataPackageView, dir: &Path) -> windows::core::Result<Option<Content>> {
    if data.Contains(&StandardDataFormats::StorageItems()?)? {
        let items = data.GetStorageItemsAsync()?.join()?;
        // Lo que aún no es un archivo, como un adjunto, viene sin ruta.
        let paths = items.into_iter().filter_map(|i| i.Path().ok()).map(|p| PathBuf::from(p.to_os_string())).filter(|p| p.exists());
        let paths: Vec<_> = paths.collect();
        if !paths.is_empty() {
            return Ok(Some(Content::Files(paths)));
        }
    }
    if data.Contains(&StandardDataFormats::WebLink()?)? {
        return Ok(Some(Content::Text(data.GetWebLinkAsync()?.join()?.AbsoluteUri()?.to_string())));
    }
    if data.Contains(&StandardDataFormats::Bitmap()?)? {
        let stream = data.GetBitmapAsync()?.join()?.OpenReadAsync()?.join()?;
        let size = u32::try_from(stream.Size()?).unwrap_or(u32::MAX);
        let got = stream.ReadAsync(&Buffer::Create(size)?, size, InputStreamOptions::None)?.join()?;
        let mut bytes = vec![0; got.Length()? as usize];
        DataReader::FromBuffer(&got)?.ReadBytes(&mut bytes)?;
        let kind = match bytes.as_slice() {
            [0x89, b'P', b'N', b'G', ..] => "png",
            [0xff, 0xd8, ..] => "jpg",
            [b'G', b'I', b'F', ..] => "gif",
            _ => "bmp",
        };
        let place = dir.join(format!("{}", std::process::id()));
        let file = place.join(format!("Imagen.{kind}"));
        fs::create_dir_all(&place).and_then(|()| fs::write(&file, bytes)).map_err(windows::core::Error::from)?;
        return Ok(Some(Content::Files(vec![file])));
    }
    if data.Contains(&StandardDataFormats::Text()?)? {
        return Ok(Some(Content::Text(data.GetTextAsync()?.join()?.to_string().trim().to_owned())).filter(|c| *c != Content::Text(String::new())));
    }
    Ok(None)
}

/// Las imágenes guardadas aquí para enviarlas ya no hacen falta al día siguiente.
fn clean(dir: &Path) {
    let old = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(24 * 3600)));
    for path in fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| old(p)) {
        let _ = if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
    }
}

fn files() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.join("compartir");
    dir.join("NexoDrop.msix").exists().then_some(dir)
}

fn installed() -> windows::core::Result<Option<HSTRING>> {
    let found = PackageManager::new()?.FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(FAMILY))?;
    found.into_iter().next().map(|p| p.Id()?.FullName()).transpose()
}

pub fn on() -> Option<bool> {
    files()?;
    installed().ok().map(|p| p.is_some())
}

pub fn set(on: bool) -> Res {
    match (on, installed().map_err(text)?) {
        (true, None) => install(),
        (false, Some(name)) => {
            let done = PackageManager::new().and_then(|m| m.RemovePackageAsync(&name)?.join()).map_err(text)?;
            done.ExtendedErrorCode().and_then(|e| e.ok()).map_err(text)
        }
        _ => Ok(()),
    }
}

fn install() -> Res {
    let dir = files().ok_or("esta copia de NexoDrop no trae lo necesario")?;
    let helper = ask_for_trust()?;
    let end = Instant::now() + PATIENCE;
    loop {
        let failed = match register(&dir) {
            Ok(()) => break Ok(()),
            Err(e) => e,
        };
        // Hasta que el ayudante pone el certificado, Windows no se fía.
        // SAFETY: el proceso sigue abierto hasta que acaba esta función.
        let working = unsafe { WaitForSingleObject(helper.0, 400) } == WAIT_TIMEOUT;
        if !working || Instant::now() > end {
            break Err(format!("Windows no lo ha aceptado: {}", failed.message()));
        }
    }
}

fn register(dir: &Path) -> windows::core::Result<()> {
    let uri = |p: &Path| Uri::CreateUri(&HSTRING::from(p.as_os_str()));
    let options = AddPackageOptions::new()?;
    options.SetExternalLocationUri(&uri(dir.parent().unwrap_or(dir))?)?;
    PackageManager::new()?.AddPackageByUriAsync(&uri(&dir.join("NexoDrop.msix"))?, &options)?.join()?.ExtendedErrorCode()?.ok()
}

struct Process(windows::Win32::Foundation::HANDLE);

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: es nuestro y se cierra una sola vez.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Arranca el ayudante. Windows pregunta a la persona si lo permite.
fn ask_for_trust() -> Res<Process> {
    let exe: Vec<u16> = std::env::current_exe().map_err(text)?.as_os_str().encode_wide().chain([0]).collect();
    let args = HSTRING::from(TRUST);
    let mut run = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(args.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: las cadenas acaban en cero y viven durante la llamada.
    match unsafe { ShellExecuteExW(&mut run) } {
        Ok(()) => Ok(Process(run.hProcess)),
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => Err("hace falta el permiso de administrador para salir en el menú Compartir".into()),
        Err(e) => Err(text(e)),
    }
}

/// Lo que hace el ayudante con el permiso: confiar en el certificado hasta que el paquete esté instalado.
fn trust_for_a_moment() -> windows::core::Result<()> {
    let cert = files().and_then(|d| fs::read(d.join("NexoDrop.cer")).ok()).unwrap_or_default();
    // SAFETY: el almacén y el certificado se usan y se cierran aquí.
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED)?;
        let place = CERT_OPEN_STORE_FLAGS(CERT_SYSTEM_STORE_LOCAL_MACHINE_ID << CERT_SYSTEM_STORE_LOCATION_SHIFT);
        let store = CertOpenStore(CERT_STORE_PROV_SYSTEM_W, Default::default(), None, place, Some(w!("TrustedPeople").as_ptr().cast()))?;
        let mut added = std::ptr::null_mut();
        let trusted = CertAddEncodedCertificateToStore(Some(store), X509_ASN_ENCODING, &cert, CERT_STORE_ADD_REPLACE_EXISTING, Some(&mut added));
        if trusted.is_ok() {
            let (all, end) = (PackageManager::new()?, Instant::now() + PATIENCE);
            // Puede instalarlo otra cuenta: quien da el permiso no tiene por qué ser quien usa NexoDrop.
            while !all.FindPackagesByPackageFamilyName(&HSTRING::from(FAMILY)).is_ok_and(|p| p.into_iter().next().is_some()) && Instant::now() < end {
                thread::sleep(Duration::from_millis(200));
            }
            CertDeleteCertificateFromStore(added)?;
        }
        CertCloseStore(Some(store), 0)?;
        trusted
    }
}
