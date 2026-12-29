//! EXPERIMENTO: hace de NexoDrop y apunta lo que le llega.
#[cfg(windows)]
fn main() {
    use std::io::Write;
    let dir = std::env::current_exe().unwrap().parent().unwrap().join("recibido.log");
    let mut log = std::fs::File::options().append(true).create(true).open(dir).unwrap();
    let _ = writeln!(log, "arranca con {:?} en {:?}", std::env::args().skip(1).collect::<Vec<_>>(), std::env::current_dir());
    match read() { Ok(s) => { let _ = writeln!(log, "{s}"); } Err(e) => { let _ = writeln!(log, "MAL {e:?}"); } }
}
#[cfg(windows)]
fn read() -> windows::core::Result<String> {
    use windows::{ApplicationModel::{AppInstance, Activation::*, DataTransfer::StandardDataFormats}, Win32::System::WinRT::*, core::Interface};
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let args = AppInstance::GetActivatedEventArgs()?;
    if args.Kind()? != ActivationKind::ShareTarget { return Ok(format!("otra activación: {:?}", args.Kind()?)); }
    let op = args.cast::<ShareTargetActivatedEventArgs>()?.ShareOperation()?;
    let data = op.Data()?;
    let mut out = format!("formatos: {:?}\n", data.AvailableFormats()?.into_iter().map(|f| f.to_string()).collect::<Vec<_>>());
    op.ReportStarted()?;
    if data.Contains(&StandardDataFormats::StorageItems()?)? {
        for item in data.GetStorageItemsAsync()?.join()? {
            let path = item.Path()?.to_string();
            out += &format!("archivo {path}: {:?}\n", std::fs::read(&path).map(|b| b.len()));
        }
    }
    if data.Contains(&StandardDataFormats::WebLink()?)? { out += &format!("enlace {}\n", data.GetWebLinkAsync()?.join()?.AbsoluteUri()?); }
    if data.Contains(&StandardDataFormats::Text()?)? { out += &format!("texto {}\n", data.GetTextAsync()?.join()?); }
    op.ReportCompleted()?;
    Ok(out + "bien, terminado")
}
#[cfg(not(windows))]
fn main() {}
