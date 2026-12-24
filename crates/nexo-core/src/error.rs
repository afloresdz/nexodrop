use thiserror::Error;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("no se encuentra el dispositivo")]
    UnknownDevice,
    #[error("no hay conexión con el dispositivo")]
    Unreachable,
    #[error("el dispositivo no está emparejado")]
    NotTrusted,
    #[error("la otra persona lo ha rechazado")]
    Declined,
    #[error("se agotó el tiempo de espera")]
    Timeout,
    #[error("cancelado")]
    Cancelled,
    #[error("no hay espacio suficiente en el disco")]
    NoSpace,
    #[error("el archivo {0} llegó dañado")]
    Corrupt(String),
    #[error("el código de emparejado no es válido")]
    BadPairing,
    #[error("los cascos están ocupados: {0}")]
    HeadsetBusy(String),
    #[error("mensaje no válido: {0}")]
    Protocol(String),
    #[error("{0}")]
    Remote(String),
    #[error("Bluetooth: {0}")]
    Audio(String),
    #[error("red: {0}")]
    Net(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

macro_rules! net_error {
    ($($t:ty),* $(,)?) => {$(
        impl From<$t> for Error {
            fn from(e: $t) -> Self { Error::Net(e.to_string()) }
        }
    )*};
}
net_error!(
    quinn::ConnectionError,
    quinn::ConnectError,
    quinn::WriteError,
    quinn::ReadError,
    quinn::ReadExactError,
    quinn::ClosedStream,
    rustls::Error,
    mdns_sd::Error,
);
