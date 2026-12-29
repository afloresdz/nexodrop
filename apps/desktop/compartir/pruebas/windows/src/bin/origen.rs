//! Hace de otra app que comparte: `origen <archivo|enlace|texto>`. Abre el menú Compartir de Windows y espera.
#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use windows::{
        ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager},
        Foundation::{TypedEventHandler, Uri},
        Storage::{IStorageItem, StorageFile},
        Win32::{
            Foundation::*, System::{LibraryLoader::GetModuleHandleW, WinRT::*},
            UI::{Shell::IDataTransferManagerInterop, WindowsAndMessaging::*},
        },
        core::*,
    };
    // Como en cualquier app, el menú sale al pulsar.
    unsafe extern "system" fn proc(w: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT {
        unsafe {
            if m == WM_LBUTTONUP {
                let shown = factory::<DataTransferManager, IDataTransferManagerInterop>().and_then(|i| i.ShowShareUIForWindow(w));
                println!("pulsado, y delante: {}. {shown:?}", GetForegroundWindow() == w);
            }
            DefWindowProcW(w, m, a, l)
        }
    }
    let what = std::env::args().nth(1).expect("qué compartir");
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let file = std::path::Path::new(&what).is_absolute().then(|| StorageFile::GetFileFromPathAsync(&HSTRING::from(&what))?.join()?.cast::<IStorageItem>().and_then(|f| AgileReference::new(&f))).transpose()?;
        let class = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: GetModuleHandleW(None)?.into(), lpszClassName: w!("origen"), ..Default::default() };
        RegisterClassW(&class);
        let window = CreateWindowExW(WS_EX_TOPMOST, w!("origen"), w!("Origen"), WS_OVERLAPPEDWINDOW | WS_VISIBLE, 60, 60, 700, 500, None, None, None, None)?;
        let _ = SetForegroundWindow(window);
        let interop = factory::<DataTransferManager, IDataTransferManagerInterop>()?;
        let manager: DataTransferManager = interop.GetForWindow(window)?;
        manager.DataRequested(&TypedEventHandler::<DataTransferManager, DataRequestedEventArgs>::new(move |_, args| {
            let data = args.ok()?.Request()?.Data()?;
            data.Properties()?.SetTitle(h!("Prueba"))?;
            if let Some(file) = &file {
                let items: windows_collections::IIterable<IStorageItem> = vec![Some(file.resolve()?)].into();
                data.SetStorageItemsReadOnly(&items)?;
            } else if what.starts_with("http") { data.SetWebLink(&Uri::CreateUri(&HSTRING::from(&what))?)?; }
            else { data.SetText(&HSTRING::from(&what))?; }
            println!("pedido lo que se comparte");
            Ok(())
        }))?;
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
    }
    Ok(())
}
#[cfg(not(windows))]
fn main() {}
