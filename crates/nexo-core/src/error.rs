use thiserror::Error;

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("no se encuentra el dispositivo")]
    UnknownDevice,
    #[error("no hay conexión con el dispositivo")]
    Unreachable,
    #[error("conexión perdida. Acerca los equipos y vuelve a intentarlo")]
    Lost,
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
    #[error("{0} no está en la misma red, y por ella no pueden cambiar de equipo los cascos")]
    TooFar(String),
    #[error("mensaje no válido: {0}")]
    Protocol(String),
    #[error("{0}")]
    Remote(String),
    #[error("Bluetooth: {0}")]
    Audio(String),
    #[error("red: {0}")]
    Net(String),
    #[error("actualización: {0}")]
    Update(String),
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
    quinn::ConnectError,
    quinn::ClosedStream,
    rustls::Error,
    mdns_sd::Error,
);

impl From<quinn::ConnectionError> for Error {
    fn from(_: quinn::ConnectionError) -> Self { Error::Lost }
}
impl From<quinn::WriteError> for Error {
    fn from(e: quinn::WriteError) -> Self {
        if matches!(e, quinn::WriteError::ConnectionLost(_)) { Error::Lost } else { Error::Net(e.to_string()) }
    }
}
impl From<quinn::ReadError> for Error {
    fn from(e: quinn::ReadError) -> Self {
        if matches!(e, quinn::ReadError::ConnectionLost(_)) { Error::Lost } else { Error::Net(e.to_string()) }
    }
}
impl From<quinn::ReadExactError> for Error {
    fn from(e: quinn::ReadExactError) -> Self {
        match e {
            quinn::ReadExactError::ReadError(e) => e.into(),
            quinn::ReadExactError::FinishedEarly(_) => Error::Net(e.to_string()),
        }
    }
}
