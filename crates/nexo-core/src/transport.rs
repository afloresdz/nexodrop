//! QUIC con TLS 1.3 mutuo. Los certificados son autofirmados: el handshake prueba la
//! posesión de la clave y la confianza se decide después comparando el `DeviceId`.

use std::{net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket}, sync::Arc, time::Duration};

use quinn::{
    AckFrequencyConfig, Connection, Endpoint, IdleTimeout, TransportConfig, VarInt,
    crypto::rustls::{QuicClientConfig, QuicServerConfig},
};
use rustls::{
    DigitallySignedStruct, DistinguishedName, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
    server::danger::{ClientCertVerified, ClientCertVerifier},
};
use serde::{Serialize, de::DeserializeOwned};
use socket2::{Domain, Protocol, Socket, Type};

use crate::{
    congestion::CalmConfig,
    error::{Error, Result},
    identity::{DeviceId, Identity},
    network::{Path, Via},
};

const ALPN: &[u8] = b"nexo/1";
const DIAL_TIMEOUT: Duration = Duration::from_secs(4);
/// Un túnel recién usado puede tener que buscar primero al otro extremo.
const FAR_TIMEOUT: Duration = Duration::from_secs(8);
/// Ventaja de la red local cuando también se puede ir por otro lado.
const HEAD_START: Duration = Duration::from_millis(400);

/// Comprueba la firma del handshake y, si se conoce, que la clave sea la esperada.
#[derive(Debug)]
struct PeerVerifier {
    provider: Arc<CryptoProvider>,
    expected: Option<DeviceId>,
}

impl PeerVerifier {
    fn check(&self, cert: &CertificateDer<'_>) -> Result<(), rustls::Error> {
        let bad = || rustls::Error::InvalidCertificate(rustls::CertificateError::ApplicationVerificationFailure);
        let id = DeviceId::from_certificate(cert).map_err(|_| bad())?;
        match self.expected {
            Some(expected) if expected != id => Err(bad()),
            _ => Ok(()),
        }
    }

    fn signature(
        &self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }
}

fn no_tls12() -> Result<HandshakeSignatureValid, rustls::Error> {
    Err(rustls::Error::PeerIncompatible(rustls::PeerIncompatible::Tls12NotOffered))
}

impl ServerCertVerifier for PeerVerifier {
    fn verify_server_cert(
        &self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        self.check(cert).map(|_| ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        no_tls12()
    }
    fn verify_tls13_signature(
        &self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.signature(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
}

impl ClientCertVerifier for PeerVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    fn verify_client_cert(
        &self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        self.check(cert).map(|_| ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        no_tls12()
    }
    fn verify_tls13_signature(
        &self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.signature(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
}

pub(crate) struct Transport {
    endpoint: Endpoint,
    pub identity: Arc<Identity>,
    pub provider: Arc<CryptoProvider>,
    /// Para lo que entra por un túnel.
    far: Arc<quinn::ServerConfig>,
}

impl Transport {
    pub fn bind(identity: Arc<Identity>, port: u16) -> Result<Self> {
        // `ring` compila sin dependencias en los cinco sistemas. Pasar a aws-lc-rs añadiría
        // intercambio de claves poscuántico; está anotado en docs/ARQUITECTURA.md.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = server_tls(&identity, &provider, None, ALPN)?;
        let crypto = QuicServerConfig::try_from(tls).map_err(|e| Error::Net(e.to_string()))?;
        let mut server = quinn::ServerConfig::with_crypto(Arc::new(crypto));
        server.max_incoming(64);
        let mut far = server.clone();
        far.transport_config(Arc::new(transport_config(true)));
        server.transport_config(Arc::new(transport_config(false)));

        let socket = open(port, true).or_else(|_| open(port, false))?;
        let endpoint = Endpoint::new(Default::default(), Some(server), socket, Arc::new(quinn::TokioRuntime))?;
        Ok(Self { endpoint, identity, provider, far: Arc::new(far) })
    }

    pub fn port(&self) -> u16 {
        self.endpoint.local_addr().map(|a| a.port()).unwrap_or_default()
    }

    /// Prueba los caminos en paralelo, con ventaja para la red local, y se queda con el primero que responda. Quien
    /// conteste tiene que demostrar que es `expected`, esté donde esté.
    pub async fn dial(&self, paths: &[Path], expected: Option<DeviceId>) -> Result<Connection> {
        let mut attempts = tokio::task::JoinSet::new();
        let lan = paths.iter().any(|p| p.via == Via::Lan);
        for &Path { addr, via, .. } in paths {
            let far = via != Via::Lan;
            let config = self.client_config(expected, far)?;
            let endpoint = self.endpoint.clone();
            attempts.spawn(async move {
                if far && lan {
                    tokio::time::sleep(HEAD_START).await;
                }
                let addr = map_for(&endpoint, addr);
                let connecting = endpoint.connect_with(config, addr, "nexo.local")?;
                tokio::time::timeout(if far { FAR_TIMEOUT } else { DIAL_TIMEOUT }, connecting)
                    .await
                    .map_err(|_| Error::Timeout)?
                    .map_err(|e| {
                        tracing::debug!("sin conexión con {addr}: {e}");
                        Error::Unreachable
                    })
            });
        }
        let mut last = Error::Unreachable;
        while let Some(res) = attempts.join_next().await {
            match res {
                Ok(Ok(conn)) => return Ok(conn),
                Ok(Err(e)) => last = e,
                Err(e) => last = Error::Net(e.to_string()),
            }
        }
        Err(last)
    }

    pub async fn accept(&self) -> Option<quinn::Incoming> {
        self.endpoint.accept().await
    }

    pub fn welcome(&self, incoming: quinn::Incoming, far: bool) -> Result<quinn::Connecting, quinn::ConnectionError> {
        if far { incoming.accept_with(self.far.clone()) } else { incoming.accept() }
    }

    pub fn close(&self) {
        self.endpoint.close(VarInt::from_u32(0), b"bye");
    }

    fn client_config(&self, expected: Option<DeviceId>, far: bool) -> Result<quinn::ClientConfig> {
        let tls = client_tls(&self.identity, &self.provider, expected, ALPN)?;
        let crypto = QuicClientConfig::try_from(tls).map_err(|e| Error::Net(e.to_string()))?;
        let mut config = quinn::ClientConfig::new(Arc::new(crypto));
        config.transport_config(Arc::new(transport_config(far)));
        Ok(config)
    }
}

pub(crate) fn server_tls(
    me: &Identity, provider: &Arc<CryptoProvider>, expected: Option<DeviceId>, alpn: &[u8],
) -> Result<rustls::ServerConfig> {
    let verifier = PeerVerifier { provider: provider.clone(), expected };
    let mut tls = rustls::ServerConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(Arc::new(verifier))
        .with_single_cert(vec![me.cert.clone()], me.private_key())?;
    tls.alpn_protocols = vec![alpn.into()];
    // Cada conexión comprueba la clave del otro extremo: sin reanudar sesiones.
    tls.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    tls.send_tls13_tickets = 0;
    Ok(tls)
}

pub(crate) fn client_tls(
    me: &Identity, provider: &Arc<CryptoProvider>, expected: Option<DeviceId>, alpn: &[u8],
) -> Result<rustls::ClientConfig> {
    let verifier = PeerVerifier { provider: provider.clone(), expected };
    let mut tls = rustls::ClientConfig::builder_with_provider(provider.clone())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_client_auth_cert(vec![me.cert.clone()], me.private_key())?;
    tls.alpn_protocols = vec![alpn.into()];
    tls.resumption = rustls::client::Resumption::disabled();
    Ok(tls)
}

/// Con `six`, un solo socket para IPv6 e IPv4. Windows lo abre solo para IPv6 si no se le pide lo contrario, y casi todas
/// las redes de casa son IPv4. Falla si el sistema no tiene IPv6.
fn open(port: u16, six: bool) -> std::io::Result<UdpSocket> {
    let socket = Socket::new(if six { Domain::IPV6 } else { Domain::IPV4 }, Type::DGRAM, Some(Protocol::UDP))?;
    if six {
        socket.set_only_v6(false)?;
    }
    // Sitio para una ráfaga mientras el procesador duerme. Es una petición: cada sistema pone su tope.
    let _ = [8, 6, 4, 2, 1].iter().any(|mb| socket.set_recv_buffer_size(mb << 20).is_ok());
    let _ = socket.set_send_buffer_size(1 << 20);
    let any: IpAddr = if six { Ipv6Addr::UNSPECIFIED.into() } else { Ipv4Addr::UNSPECIFIED.into() };
    socket.bind(&SocketAddr::new(any, port).into())?;
    Ok(socket.into())
}

/// Un socket de doble pila solo acepta destinos IPv4 en forma `::ffff:a.b.c.d`.
fn map_for(endpoint: &Endpoint, addr: SocketAddr) -> SocketAddr {
    match (endpoint.local_addr(), addr) {
        (Ok(SocketAddr::V6(_)), SocketAddr::V4(v4)) => (v4.ip().to_ipv6_mapped(), v4.port()).into(),
        _ => addr,
    }
}

/// `far`: por un túnel, que en un móvil suele ir con datos. Cada señal de vida despierta la radio, así que son pocas; a
/// cambio, se tarda más en notar que el otro se ha ido.
fn transport_config(far: bool) -> TransportConfig {
    let (alive, idle) = if far { (30, 95) } else { (4, 12) };
    let mut t = TransportConfig::default();
    t.keep_alive_interval(Some(Duration::from_secs(alive)));
    t.max_idle_timeout(Some(IdleTimeout::from(VarInt::from_u32(idle * 1000))));
    t.max_concurrent_bidi_streams(VarInt::from_u32(64));
    t.max_concurrent_uni_streams(VarInt::from_u32(16));
    // Ventanas holgadas: en LAN el límite debe ser la radio, no el control de flujo.
    t.stream_receive_window(VarInt::from_u32(16 << 20));
    t.receive_window(VarInt::from_u32(32 << 20));
    // Lo que se deja en cola cuenta ya como enviado: con más, el progreso marcaría 100 % mucho antes de llegar.
    t.send_window(4 << 20);
    t.congestion_controller_factory(Arc::new(CalmConfig));
    // Por wifi, avisar de cada par de paquetes recibidos quita sitio a los propios datos.
    let mut acks = AckFrequencyConfig::default();
    acks.ack_eliciting_threshold(VarInt::from_u32(32)).max_ack_delay(Some(Duration::from_millis(10)));
    t.ack_frequency_config(Some(acks));
    t
}

pub(crate) fn peer_id(conn: &Connection) -> Result<DeviceId> {
    let certs = conn
        .peer_identity()
        .and_then(|i| i.downcast::<Vec<CertificateDer<'static>>>().ok())
        .ok_or_else(|| Error::Protocol("falta el certificado".into()))?;
    DeviceId::from_certificate(certs.first().ok_or_else(|| Error::Protocol("sin certificado".into()))?)
}

/// Tramas: longitud `u32` y MessagePack con nombres de campo, para poder añadir
/// campos en versiones futuras sin romper las antiguas.
pub(crate) fn frame<T: Serialize>(msg: &T) -> Result<Vec<u8>> {
    let mut out = vec![0; 4];
    rmp_serde::encode::write_named(&mut out, msg).map_err(|e| Error::Protocol(e.to_string()))?;
    let len = u32::try_from(out.len() - 4).map_err(|_| Error::Protocol("mensaje demasiado grande".into()))?;
    out[..4].copy_from_slice(&len.to_be_bytes());
    Ok(out)
}

pub(crate) async fn send_msg<T: Serialize>(s: &mut quinn::SendStream, msg: &T) -> Result<()> {
    s.write_all(&frame(msg)?).await?;
    Ok(())
}

pub(crate) async fn recv_msg<T: DeserializeOwned>(s: &mut quinn::RecvStream, limit: usize) -> Result<T> {
    let mut len = [0; 4];
    s.read_exact(&mut len).await?;
    let len = u32::from_be_bytes(len) as usize;
    if len > limit {
        return Err(Error::Protocol(format!("mensaje de {len} bytes")));
    }
    // Reserva según llega: un extremo hostil no puede hacernos reservar `limit` de golpe.
    let mut body = Vec::with_capacity(len.min(64 << 10));
    while body.len() < len {
        let want = (len - body.len()).min(64 << 10);
        let chunk = s.read_chunk(want, true).await?;
        body.extend_from_slice(&chunk.ok_or_else(|| Error::Protocol("mensaje cortado".into()))?.bytes);
    }
    rmp_serde::from_slice(&body).map_err(|e| Error::Protocol(e.to_string()))
}
