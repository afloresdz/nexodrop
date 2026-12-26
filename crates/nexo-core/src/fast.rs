//! El camino rápido: en la red local, los archivos van por TCP con el mismo TLS y las mismas claves que lo demás.
//!
//! QUIC va sobre UDP, y hay sistemas que lo atienden paquete a paquete: en un Mac con cortafuegos, eso solo ya gasta un
//! núcleo a unos 35 MB/s. Con TCP lo hace el sistema por bloques. Quien recibe abre una puerta para ese envío y la cierra al
//! acabar; si quien envía no puede entrar, los archivos van por QUIC.

use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6, UdpSocket},
    sync::Arc,
    time::Duration,
};

use quinn::Connection;
use rustls::pki_types::ServerName;
use tokio::{io::BufReader, net::{TcpListener, TcpStream}};
use tokio_rustls::{TlsAcceptor, TlsConnector, TlsStream};

use crate::{
    error::{Error, Result},
    identity::DeviceId,
    transport::{Transport, client_tls, server_tls},
};

const ALPN: &[u8] = b"nexo-tcp/1";
/// Con menos que esto por enviar, abrir el camino cuesta más de lo que ahorra.
pub(crate) const WORTH_IT: u64 = 2 << 20;
/// En la misma red se entra en milisegundos. Si no, hay un cortafuegos por medio.
const DIAL_TIMEOUT: Duration = Duration::from_millis(1500);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// TLS lee de poco en poco: así cada viaje al sistema trae mucho.
const READ_AHEAD: usize = 256 << 10;

pub(crate) type Line = TlsStream<BufReader<TcpStream>>;

/// Por donde entran los archivos de un envío. Solo puede pasar quien lo ofreció.
pub(crate) struct Door {
    listener: TcpListener,
    tls: TlsAcceptor,
}

impl Door {
    pub fn port(&self) -> Option<u16> {
        self.listener.local_addr().ok().map(|a| a.port())
    }

    pub async fn knock(&self) -> std::io::Result<TcpStream> {
        Ok(self.listener.accept().await?.0)
    }

    /// Falla si quien llama no demuestra ser quien ofreció el envío.
    pub async fn admit(&self, tcp: TcpStream) -> Result<Line> {
        tcp.set_nodelay(true)?;
        let line = self.tls.accept(BufReader::with_capacity(READ_AHEAD, tcp));
        Ok(tokio::time::timeout(HANDSHAKE_TIMEOUT, line).await.map_err(|_| Error::Timeout)??.into())
    }
}

impl Transport {
    /// Escucha solo en la dirección por la que ya se habla con ese equipo, a ser posible en el puerto de siempre.
    pub async fn open_door(&self, conn: &Connection, from: DeviceId) -> Result<Door> {
        let ip = local_ip(conn)?;
        let at = |port| beside(conn, ip, port);
        let listener = match TcpListener::bind(at(self.port())).await {
            Ok(l) => l,
            Err(_) => TcpListener::bind(at(0)).await?,
        };
        let tls = server_tls(&self.identity, &self.provider, Some(from), ALPN)?;
        Ok(Door { listener, tls: TlsAcceptor::from(Arc::new(tls)) })
    }

    /// Entra por la puerta que ha abierto `to`, que está donde la conexión que ya se tiene con él.
    pub async fn enter(&self, conn: &Connection, to: DeviceId, port: u16) -> Result<Line> {
        let tls = client_tls(&self.identity, &self.provider, Some(to), ALPN)?;
        let addr = beside(conn, conn.remote_address().ip(), port);
        let line = async {
            let tcp = TcpStream::connect(addr).await?;
            tcp.set_nodelay(true)?;
            let name = ServerName::try_from("nexo.local").expect("es un nombre válido");
            TlsConnector::from(Arc::new(tls)).connect(name, BufReader::with_capacity(READ_AHEAD, tcp)).await
        };
        Ok(tokio::time::timeout(DIAL_TIMEOUT, line).await.map_err(|_| Error::Timeout)??.into())
    }
}

/// La dirección de este equipo en esa conexión. Si la abrió él, QUIC no la sabe: es la que use el sistema para ir allí.
fn local_ip(conn: &Connection) -> std::io::Result<IpAddr> {
    if let Some(ip) = conn.local_ip() {
        return Ok(ip);
    }
    let peer = beside(conn, conn.remote_address().ip(), conn.remote_address().port());
    let any: IpAddr = if peer.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let socket = UdpSocket::bind((any, 0))?;
    socket.connect(peer)?; // en UDP no envía nada
    Ok(socket.local_addr()?.ip())
}

/// Las direcciones IPv6 de enlace (`fe80::`) solo valen junto con la interfaz, que es la misma de la conexión.
fn beside(conn: &Connection, ip: IpAddr, port: u16) -> SocketAddr {
    match (ip.to_canonical(), conn.remote_address()) {
        (IpAddr::V6(ip), SocketAddr::V6(peer)) => SocketAddrV6::new(ip, port, 0, peer.scope_id()).into(),
        (ip, _) => (ip, port).into(),
    }
}
