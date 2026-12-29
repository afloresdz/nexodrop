use std::{
    collections::BTreeMap,
    io,
    sync::OnceLock,
    time::{Duration, Instant},
};

use nexo_core::{AudioRouter, Headset};
use windows::{
    Win32::{
        Devices::Properties::{DEVPKEY_Device_ContainerId, DEVPKEY_DeviceInterface_FriendlyName},
        Foundation::{HGLOBAL, PROPERTYKEY},
        Media::{
            Audio::{
                AudioSessionStateActive, DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_UNPLUGGED, EDataFlow,
                ERole, Endpoints::IAudioMeterInformation, IAudioSessionManager2, IDeviceTopology, IMMDevice,
                IMMDeviceEnumerator, IPart, MMDeviceEnumerator, eCapture, eCommunications, eMultimedia, eRender,
            },
            KernelStreaming::{
                IKsControl, KSIDENTIFIER, KSIDENTIFIER_0, KSIDENTIFIER_0_0, KSPROPERTY_ONESHOT_DISCONNECT,
                KSPROPERTY_ONESHOT_RECONNECT, KSPROPERTY_TYPE_GET, KSPROPSETID_BtAudio,
            },
        },
        System::{
            Com::{
                CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
                STGM_READ,
            },
            DataExchange::{
                CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
                OpenClipboard, RegisterClipboardFormatW,
            },
            Memory::{GlobalLock, GlobalSize, GlobalUnlock},
        },
    },
    core::{GUID, HSTRING, Interface, PWSTR, w},
};

// ---- Portapapeles --------------------------------------------------------------

pub fn change_count() -> Option<u64> {
    // 0 significa que no hay permiso para consultarlo.
    match unsafe { GetClipboardSequenceNumber() } {
        0 => None,
        n => Some(n.into()),
    }
}

/// Formatos documentados con los que una app pide que su copia no se guarde ni se envíe.
pub fn is_concealed() -> bool {
    static FORMATS: OnceLock<[u32; 3]> = OnceLock::new();
    let [exclude, history, cloud] = *FORMATS.get_or_init(|| unsafe {
        [
            RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")),
            RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")),
            RegisterClipboardFormatW(w!("CanUploadToCloudClipboard")),
        ]
    });
    let has = |f| unsafe { IsClipboardFormatAvailable(f).is_ok() };
    if has(exclude) {
        return true;
    }
    // Los otros dos llevan un DWORD: 0 prohíbe, 1 permite.
    [history, cloud].into_iter().any(|f| has(f) && read_dword(f) != Some(1))
}

fn read_dword(format: u32) -> Option<u32> {
    unsafe {
        OpenClipboard(None).ok()?;
        let value = GetClipboardData(format).ok().and_then(|h| {
            let mem = HGLOBAL(h.0);
            if GlobalSize(mem) < 4 {
                return None;
            }
            let ptr = GlobalLock(mem) as *const u32;
            let value = (!ptr.is_null()).then(|| ptr.read_unaligned());
            let _ = GlobalUnlock(mem);
            value
        });
        let _ = CloseClipboard();
        value
    }
}

// ---- Cascos --------------------------------------------------------------------

/// Windows no ofrece una API para conectar audio Bluetooth. La vía es la del panel de
/// sonido: enviar RECONNECT/DISCONNECT al controlador a través de Core Audio.
pub struct Router;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(8);

/// Una unidad física: agrupa sus salidas de música (A2DP) y de llamadas (HFP).
#[derive(Default)]
struct Unit {
    address: Option<String>,
    name: String,
    active: bool,
    low_energy: bool,
    controls: Vec<IKsControl>,
}

impl AudioRouter for Router {
    fn headsets(&self) -> io::Result<Vec<Headset>> {
        Ok(units()?
            .into_iter()
            .filter_map(|u| Some(Headset { address: u.address?, name: u.name, connected: u.active, battery: None, low_energy: u.low_energy }))
            .collect())
    }

    fn connect(&self, address: &str) -> io::Result<()> {
        self.send(address, KSPROPERTY_ONESHOT_RECONNECT.0 as u32, true)
    }

    fn disconnect(&self, address: &str) -> io::Result<()> {
        self.send(address, KSPROPERTY_ONESHOT_DISCONNECT.0 as u32, false)
    }

    fn playing(&self) -> bool {
        let peak = || -> windows::core::Result<f32> {
            unsafe { default_device(eRender, eMultimedia)?.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None)?.GetPeakValue() }
        };
        peak().is_ok_and(|p| p > 0.0005)
    }

    /// Micrófono en uso ⇒ llamada.
    fn in_call(&self) -> bool {
        let active = || -> windows::core::Result<bool> {
            unsafe {
                let device = default_device(eCapture, eCommunications)?;
                let sessions = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?.GetSessionEnumerator()?;
                for i in 0..sessions.GetCount()? {
                    if sessions.GetSession(i)?.GetState()? == AudioSessionStateActive {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        };
        active().unwrap_or(false)
    }
}

impl Router {
    fn send(&self, address: &str, command: u32, want: bool) -> io::Result<()> {
        let unit = find(address)?;
        if unit.active == want {
            return Ok(());
        }
        let property = KSIDENTIFIER {
            Anonymous: KSIDENTIFIER_0 {
                Anonymous: KSIDENTIFIER_0_0 { Set: KSPROPSETID_BtAudio, Id: command, Flags: KSPROPERTY_TYPE_GET },
            },
        };
        let mut sent = false;
        for control in &unit.controls {
            let mut returned = 0;
            let res = unsafe {
                control.KsProperty(&property, size_of::<KSIDENTIFIER>() as u32, std::ptr::null_mut(), 0, &mut returned)
            };
            sent |= res.is_ok();
        }
        if !sent {
            return Err(io::Error::other("el controlador Bluetooth no admite la orden"));
        }
        let start = Instant::now();
        while start.elapsed() < CONNECT_TIMEOUT {
            if find(address)?.active == want {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err(io::Error::new(io::ErrorKind::TimedOut, "los cascos no responden"))
    }
}

fn find(address: &str) -> io::Result<Unit> {
    units()?
        .into_iter()
        .find(|u| u.address.as_deref() == Some(address))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Windows no conoce esos cascos"))
}

fn enumerator() -> windows::core::Result<IMMDeviceEnumerator> {
    unsafe {
        // Los hilos del motor se reutilizan: iniciar COM dos veces es inocuo.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
}

fn default_device(flow: EDataFlow, role: ERole) -> windows::core::Result<IMMDevice> {
    unsafe { enumerator()?.GetDefaultAudioEndpoint(flow, role) }
}

fn units() -> io::Result<Vec<Unit>> {
    let run = || -> windows::core::Result<Vec<Unit>> {
        let mut units: BTreeMap<u128, Unit> = BTreeMap::new();
        unsafe {
            let enumerator = enumerator()?;
            let states = DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0);
            let devices = enumerator.EnumAudioEndpoints(eRender, states)?;
            for i in 0..devices.GetCount()? {
                let endpoint = devices.Item(i)?;
                // Los dispositivos que no son Bluetooth fallan aquí o no llevan «bth».
                let Ok((id, control)) = adapter(&enumerator, &endpoint) else { continue };
                if !id.to_ascii_lowercase().contains("bth") {
                    continue;
                }
                let store = endpoint.OpenPropertyStore(STGM_READ)?;
                let container = store.GetValue(&key(DEVPKEY_Device_ContainerId))?;
                let container = container_id(&container).unwrap_or_default();
                let unit = units.entry(container.to_u128()).or_default();
                unit.low_energy = id.to_ascii_lowercase().contains("bthle");
                unit.address = unit.address.take().or_else(|| crate::address_in_device_id(&id));
                unit.active |= endpoint.GetState()? == DEVICE_STATE_ACTIVE;
                let name = store.GetValue(&key(DEVPKEY_DeviceInterface_FriendlyName))?.to_string();
                let name = tidy(&name);
                if unit.name.is_empty() || name.len() < unit.name.len() {
                    unit.name = name;
                }
                unit.controls.push(control);
            }
        }
        Ok(units.into_values().collect())
    };
    run().map_err(io::Error::other)
}

/// Del extremo de audio al adaptador Bluetooth que hay detrás.
unsafe fn adapter(
    enumerator: &IMMDeviceEnumerator, endpoint: &IMMDevice,
) -> windows::core::Result<(String, IKsControl)> {
    unsafe {
        let topology: IDeviceTopology = endpoint.Activate(CLSCTX_ALL, None)?;
        let part: IPart = topology.GetConnector(0)?.GetConnectedTo()?.cast()?;
        let raw: PWSTR = part.GetTopologyObject()?.GetDeviceId()?;
        let id = raw.to_string().unwrap_or_default();
        CoTaskMemFree(Some(raw.0 as *const _));
        let device = enumerator.GetDevice(&HSTRING::from(&id))?;
        Ok((id, device.Activate(CLSCTX_ALL, None)?))
    }
}

fn key(k: windows::Win32::Foundation::DEVPROPKEY) -> PROPERTYKEY {
    PROPERTYKEY { fmtid: k.fmtid, pid: k.pid }
}

fn container_id(v: &windows::Win32::System::Com::StructuredStorage::PROPVARIANT) -> Option<GUID> {
    use windows::Win32::System::Variant::VT_CLSID;
    unsafe {
        let inner = &v.Anonymous.Anonymous;
        if inner.vt != VT_CLSID || inner.Anonymous.puuid.is_null() {
            return None;
        }
        Some(*inner.Anonymous.puuid)
    }
}

/// «WH-1000XM5 Hands-Free AG Audio» → «WH-1000XM5».
fn tidy(name: &str) -> String {
    let mut name = name.trim();
    for suffix in ["Hands-Free AG Audio", "Hands-Free", "Stereo"] {
        name = name.strip_suffix(suffix).unwrap_or(name).trim_end();
    }
    name.to_owned()
}
