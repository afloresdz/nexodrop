//! Por qué red se llega a cada equipo: la local, Tailscale, otra VPN o internet.
//!
//! No se adivina por la forma de la dirección: se pregunta al sistema desde qué interfaz saldría un paquete. Así también
//! se acierta con las redes locales que se alcanzan a través de un túnel, y con los túneles que tapan la red local.
//!
//! Una dirección no da ningún permiso. Solo sirve para llamar: quien conteste tiene que probar con su clave que es el
//! equipo que se busca, igual que en la red local.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};

use serde::{Deserialize, Serialize};

/// Más direcciones no son de un equipo de verdad.
const MAX_SPOTS: usize = 8;

/// Por dónde va una conexión.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Via {
    Lan,
    Tailscale,
    Vpn,
    Internet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Dentro del propio equipo: bucle local, máquinas virtuales y contenedores.
    Inner,
    Lan,
    Tailscale,
    Vpn,
    /// Datos móviles: por ahí no se llega a ninguna dirección privada.
    Cellular,
}

impl Kind {
    fn tunnel(self) -> bool {
        matches!(self, Self::Tailscale | Self::Vpn)
    }
}

/// Una dirección de este equipo y la interfaz que la tiene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interface {
    pub ip: IpAddr,
    pub prefix: u8,
    pub kind: Kind,
}

impl Interface {
    fn holds(&self, ip: IpAddr) -> bool {
        let same = |a: u128, b: u128, bits: u32| {
            let host = bits - u32::from(self.prefix).min(bits);
            a.checked_shr(host).unwrap_or(0) == b.checked_shr(host).unwrap_or(0)
        };
        match (self.ip, ip) {
            (IpAddr::V4(a), IpAddr::V4(b)) => same(a.to_bits().into(), b.to_bits().into(), 32),
            (IpAddr::V6(a), IpAddr::V6(b)) => same(a.to_bits(), b.to_bits(), 128),
            _ => false,
        }
    }
}

/// Lo que se pregunta al sistema. Las pruebas ponen otra.
pub trait Network: Send + Sync {
    fn interfaces(&self) -> Vec<Interface>;
    /// Dirección propia desde la que saldría algo hacia `to`. No envía nada.
    fn source(&self, to: SocketAddr) -> Option<IpAddr>;
    /// El sistema prohíbe enviar a la red local de `lan`: es lo que hacen las VPN de privacidad.
    fn barred(&self, lan: &Interface) -> bool;
}

/// Una dirección en la que escucha un equipo, tal como se cuenta a los demás de la misma persona.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Spot {
    pub addr: SocketAddr,
    /// Es de un túnel: solo se la llama a través de otro.
    #[serde(default)]
    pub tunnel: bool,
}

/// Un camino que merece la pena probar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Path {
    pub addr: SocketAddr,
    pub via: Via,
    /// En la misma subred: si está encendido, responde enseguida.
    pub near: bool,
}

/// Solo direcciones que no salen a internet. Se aplica al contarlas y otra vez al recibirlas: nadie puede hacer que los
/// equipos de otra persona llamen a un servidor de fuera, y las direcciones públicas no se cuentan a nadie.
pub(crate) fn private(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.is_private() || shared_v4(ip),
        IpAddr::V6(ip) => ip.is_unique_local(),
    }
}

/// 100.64.0.0/10: la que usa Tailscale, y también los operadores.
fn shared_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    a == 100 && b & 0xc0 == 64
}

/// fd7a:115c:a1e0::/48, solo de Tailscale.
fn tailscale_v6(ip: Ipv6Addr) -> bool {
    ip.segments()[..3] == [0xfd7a, 0x115c, 0xa1e0]
}

fn tailscale_range(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => shared_v4(ip),
        IpAddr::V6(ip) => tailscale_v6(ip),
    }
}

fn tellable(ip: IpAddr) -> bool {
    // Las pruebas hablan por el bucle local.
    private(ip) || cfg!(test) && ip.to_canonical().is_loopback()
}

/// Las direcciones que este equipo cuenta a los de la misma persona.
pub(crate) fn own_spots(list: &[Interface], port: u16) -> Vec<Spot> {
    let mut mine: Vec<_> = list
        .iter()
        .filter(|i| matches!(i.kind, Kind::Lan | Kind::Tailscale | Kind::Vpn) && tellable(i.ip))
        .map(|i| Spot { addr: SocketAddr::new(i.ip, port), tunnel: i.kind.tunnel() })
        .collect();
    mine.sort_by_key(|s| (s.addr.is_ipv6(), s.tunnel, s.addr));
    mine.dedup();
    mine.truncate(MAX_SPOTS);
    mine
}

/// Las que cuenta otro, sin fiarse de lo que mande.
pub(crate) fn clean_spots(list: Vec<Spot>) -> Vec<Spot> {
    let mut out: Vec<Spot> = Vec::new();
    for s in list.into_iter().take(4 * MAX_SPOTS) {
        let spot = Spot { addr: SocketAddr::new(s.addr.ip().to_canonical(), s.addr.port()), ..s };
        if clean_addr(spot.addr) && out.len() < MAX_SPOTS && out.iter().all(|o| o.addr != spot.addr) {
            out.push(spot);
        }
    }
    out
}

pub(crate) fn clean_addr(addr: SocketAddr) -> bool {
    addr.port() != 0 && tellable(addr.ip())
}

fn kind_of(list: &[Interface], ip: IpAddr) -> Option<Kind> {
    let ip = ip.to_canonical();
    list.iter().find(|i| i.ip == ip).map(|i| i.kind)
}

pub(crate) fn tunnel_end(list: &[Interface], local: Option<IpAddr>) -> bool {
    local.and_then(|ip| kind_of(list, ip)).is_some_and(Kind::tunnel)
}

fn on_link(list: &[Interface], ip: IpAddr) -> bool {
    list.iter().any(|i| matches!(i.kind, Kind::Lan | Kind::Inner) && i.holds(ip))
}

/// Por dónde se llega a `to`. `local` es la dirección propia por la que entró, si se sabe. `None`: no hay por dónde.
pub(crate) fn via(net: &dyn Network, list: &[Interface], to: SocketAddr, local: Option<IpAddr>) -> Option<Via> {
    let ip = to.ip().to_canonical();
    let source = net.source(SocketAddr::new(ip, to.port()));
    let kinds = [source.and_then(|ip| kind_of(list, ip)), local.and_then(|ip| kind_of(list, ip))];
    if kinds.contains(&Some(Kind::Tailscale)) {
        return Some(Via::Tailscale);
    }
    if kinds.contains(&Some(Kind::Vpn)) {
        return Some(Via::Vpn);
    }
    source?;
    let link_local = match ip {
        IpAddr::V4(ip) => ip.is_link_local(),
        IpAddr::V6(ip) => ip.is_unicast_link_local(),
    };
    let here = on_link(list, ip) || private(ip) || ip.is_loopback() || link_local;
    match kinds[0] {
        Some(Kind::Cellular) if here => None,
        _ if here => Some(Via::Lan),
        _ => Some(Via::Internet),
    }
}

/// Como [`via`], para una conexión que ya existe e iba por `was`. `None`: su red ha desaparecido.
pub(crate) fn still(
    net: &dyn Network, list: &[Interface], to: SocketAddr, local: Option<IpAddr>, was: Option<Via>,
) -> Option<Via> {
    if !list.is_empty() && local.is_some_and(|ip| kind_of(list, ip).is_none()) {
        return None;
    }
    match via(net, list, to, local)? {
        // Al cerrar el túnel, el sistema la mandaría por la red en la que se esté.
        Via::Lan if was != Some(Via::Lan) && !on_link(list, to.ip().to_canonical()) => None,
        Via::Internet if matches!(was, Some(Via::Tailscale | Via::Vpn)) => None,
        via => Some(via),
    }
}

/// De las direcciones conocidas de otro equipo, las que ahora mismo llevan a alguna parte.
pub(crate) fn paths(net: &dyn Network, list: &[Interface], known: &[Spot], port: u16) -> Vec<Path> {
    let mut out: Vec<Path> = Vec::new();
    for s in known {
        let ip = s.addr.ip().to_canonical();
        let addr = SocketAddr::new(ip, s.addr.port());
        let mine = addr.port() == port && kind_of(list, ip).is_some();
        if mine || out.iter().any(|p| p.addr == addr) {
            continue;
        }
        let near = on_link(list, ip);
        match via(net, list, addr, None) {
            // Con el túnel cerrado saldría por la red en la que se esté, que puede ser la de un bar.
            Some(Via::Lan) if !near && (s.tunnel || tailscale_range(ip)) => {}
            Some(via) => out.push(Path { addr, via, near: near && via == Via::Lan }),
            None => {}
        }
    }
    out
}

/// Una VPN de este equipo se queda con lo que va a la red local, o no lo deja salir.
pub(crate) fn lan_hidden(net: &dyn Network, list: &[Interface]) -> bool {
    let tunnelled = |ip: Ipv4Addr| {
        net.source(SocketAddr::from((ip, 9))).and_then(|ip| kind_of(list, ip)).is_some_and(Kind::tunnel)
    };
    // Una dirección de internet reservada para ejemplos: basta con saber por dónde saldría.
    if !tunnelled(Ipv4Addr::new(203, 0, 113, 1)) {
        return false;
    }
    list.iter().filter(|i| i.kind == Kind::Lan && i.prefix <= 30 && private(i.ip)).any(|i| match i.ip {
        IpAddr::V4(ip) => {
            let first = (ip.to_bits() & (u32::MAX << (32 - u32::from(i.prefix).max(1)))) + 1;
            let other = if first == ip.to_bits() { first + 1 } else { first };
            tunnelled(Ipv4Addr::from_bits(other)) || net.barred(i)
        }
        IpAddr::V6(_) => false,
    })
}

/// La red de verdad.
pub(crate) struct System;

impl Network for System {
    fn interfaces(&self) -> Vec<Interface> {
        let all = if_addrs::get_if_addrs().unwrap_or_else(|e| {
            tracing::warn!("no se pueden leer las interfaces de red: {e}");
            Vec::new()
        });
        let tailscale: Vec<&str> = all
            .iter()
            .filter(|i| matches!(i.ip(), IpAddr::V6(ip) if tailscale_v6(ip)))
            .map(|i| i.name.as_str())
            .collect();
        let mut out: Vec<_> = all
            .iter()
            .map(|i| {
                let prefix = match &i.addr {
                    if_addrs::IfAddr::V4(a) => a.prefixlen,
                    if_addrs::IfAddr::V6(a) => a.prefixlen,
                };
                let kind = if i.is_loopback() {
                    Kind::Inner
                } else if tailscale.contains(&i.name.as_str()) {
                    Kind::Tailscale
                } else {
                    // En Windows los túneles se declaran como una tarjeta más, pero con una máscara de una sola dirección.
                    let alone = cfg!(windows) && i.ip().is_ipv4() && prefix >= 31;
                    kind_by_name(&i.name, i.is_p2p() || alone)
                };
                Interface { ip: i.ip(), prefix, kind }
            })
            .collect();
        // El sistema no promete ningún orden, y se compara con la lectura anterior.
        out.sort_by_key(|i| (i.ip, i.prefix));
        out
    }

    fn source(&self, to: SocketAddr) -> Option<IpAddr> {
        let any: IpAddr = if to.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
        let socket = UdpSocket::bind((any, 0)).ok()?;
        // En UDP «conectar» solo elige la ruta: no sale ningún paquete.
        socket.connect(to).ok()?;
        Some(socket.local_addr().ok()?.ip())
    }

    fn barred(&self, lan: &Interface) -> bool {
        let IpAddr::V4(ip) = lan.ip else { return false };
        // A la difusión de la subred, para que no dependa de que haya alguien en una dirección concreta. Va vacío.
        let last = Ipv4Addr::from_bits(ip.to_bits() | u32::MAX.checked_shr(lan.prefix.into()).unwrap_or(0));
        let send = || {
            let socket = UdpSocket::bind((ip, 0))?;
            socket.set_broadcast(true)?;
            socket.send_to(&[], (last, 9))
        };
        match send() {
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => true,
            // El cortafuegos de macOS lo cuenta como «sin ruta».
            Err(e) => cfg!(target_vendor = "apple") && e.raw_os_error() == Some(65),
            Ok(_) => false,
        }
    }
}

/// `point` es si el sistema la declara de punto a punto. Los nombres de Windows los ve la persona: «Tailscale»,
/// «NordLynx», «vEthernet (WSL)».
fn kind_by_name(name: &str, point: bool) -> Kind {
    const CELLULAR: [&str; 11] =
        ["rmnet", "rev_rmnet", "ccmni", "pdp", "wwan", "seth", "sipa", "clat", "v4-", "umts", "cellular"];
    const INNER: [&str; 14] = [
        "docker", "br-", "virbr", "vmnet", "vboxnet", "podman", "lxc", "lxdbr", "incusbr", "cni", "flannel",
        "vmware network adapter", "vethernet (wsl", "vethernet (default switch",
    ];
    const TUNNEL: [&str; 8] = ["tun", "tap", "utun", "wg", "ppp", "ipsec", "zt", "feth"];
    const VPN: [&str; 11] = [
        "vpn", "wireguard", "zerotier", "nordlynx", "wintun", "proton", "mullvad", "hamachi", "warp", "netbird", "nebula",
    ];
    let name = name.to_lowercase();
    let starts = |list: &[&str]| list.iter().any(|p| name.starts_with(p));
    // «vEthernet» es otra cosa: en Windows puede ser la tarjeta por la que se sale a la red.
    let veth = name.starts_with("veth") && !name.starts_with("vethernet");
    if name.contains("tailscale") {
        Kind::Tailscale
    } else if starts(&CELLULAR) {
        Kind::Cellular
    } else if starts(&INNER) || name.contains("virtualbox host-only") || veth {
        Kind::Inner
    } else if point || starts(&TUNNEL) || VPN.iter().any(|v| name.contains(v)) {
        Kind::Vpn
    } else {
        Kind::Lan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ip: &str, prefix: u8, kind: Kind) -> Interface {
        Interface { ip: ip.parse().unwrap(), prefix, kind }
    }

    fn spot(addr: &str, tunnel: bool) -> Spot {
        Spot { addr: addr.parse().unwrap(), tunnel }
    }

    /// Una tabla de rutas de mentira: gana la más concreta, como en las de verdad.
    struct Routes(Vec<(Interface, IpAddr)>, bool);

    impl Routes {
        fn new(rows: &[(&str, u8, &str)]) -> Self {
            let row = |&(net, prefix, from): &(&str, u8, &str)| (at(net, prefix, Kind::Lan), from.parse().unwrap());
            Self(rows.iter().map(row).collect(), false)
        }
    }

    impl Network for Routes {
        fn interfaces(&self) -> Vec<Interface> {
            Vec::new()
        }
        fn source(&self, to: SocketAddr) -> Option<IpAddr> {
            self.0.iter().filter(|(net, _)| net.holds(to.ip())).max_by_key(|(net, _)| net.prefix).map(|(_, from)| *from)
        }
        fn barred(&self, _: &Interface) -> bool {
            self.1
        }
    }

    fn goes(net: &Routes, list: &[Interface], to: &str) -> Option<Via> {
        via(net, list, SocketAddr::new(to.parse().unwrap(), 47821), None)
    }

    #[test]
    fn interfaces_are_told_apart() {
        for (name, point, kind) in [
            ("en0", false, Kind::Lan),
            ("wlan0", false, Kind::Lan),
            ("Wi-Fi", false, Kind::Lan),
            ("Ethernet 2", false, Kind::Lan),
            ("vEthernet (External)", false, Kind::Lan),
            ("tailscale0", true, Kind::Tailscale),
            ("Tailscale", false, Kind::Tailscale),
            ("utun4", true, Kind::Vpn),
            ("tun0", true, Kind::Vpn),
            ("NordLynx", false, Kind::Vpn),
            ("ZeroTier One [8056c2e21c000001]", false, Kind::Vpn),
            ("algo raro", true, Kind::Vpn),
            // Un operador puede dar una 100.64.x.x, como Tailscale.
            ("rmnet_data0", true, Kind::Cellular),
            ("docker0", false, Kind::Inner),
            ("vEthernet (WSL (Hyper-V firewall))", false, Kind::Inner),
        ] {
            assert_eq!(kind_by_name(name, point), kind, "{name}");
        }
    }

    #[test]
    fn public_and_odd_addresses_are_never_told_nor_believed() {
        for ok in ["192.168.4.20", "10.0.0.7", "172.16.3.4", "100.101.1.2", "fd7a:115c:a1e0::1", "::ffff:10.0.0.7"] {
            assert!(private(ok.parse().unwrap()), "{ok}");
        }
        for bad in [
            "8.8.8.8", "100.63.0.1", "100.128.0.1", "172.32.0.1", "127.0.0.1", "0.0.0.0", "255.255.255.255", "224.0.0.251",
            "169.254.169.254", "2001:4860:4860::8888", "::1", "::", "fe80::1", "ff02::fb", "::ffff:8.8.8.8",
        ] {
            assert!(!private(bad.parse().unwrap()), "{bad}");
        }
        let told = vec![spot("8.8.8.8:47821", false), spot("192.168.4.20:0", false), spot("10.0.0.7:47821", false)];
        assert_eq!(clean_spots(told), [spot("10.0.0.7:47821", false)]);
        let many = (0..200).map(|n| spot(&format!("10.0.0.{n}:47821"), false)).collect();
        assert_eq!(clean_spots(many).len(), MAX_SPOTS);
    }

    #[test]
    fn only_home_and_tunnel_addresses_are_told() {
        let list = [
            at("127.0.0.1", 8, Kind::Inner),
            at("172.17.0.1", 16, Kind::Inner),
            at("100.70.1.1", 10, Kind::Cellular),
            at("100.101.1.1", 32, Kind::Tailscale),
            at("192.168.4.20", 24, Kind::Lan),
            at("81.40.1.2", 24, Kind::Lan),
            at("2a02:9130::7", 64, Kind::Lan),
            at("fe80::1", 64, Kind::Lan),
        ];
        assert_eq!(own_spots(&list, 47821), [spot("192.168.4.20:47821", false), spot("100.101.1.1:47821", true)]);
    }

    #[test]
    fn the_way_out_decides_not_the_address() {
        let list = [
            at("192.168.4.20", 24, Kind::Lan),
            at("100.101.1.1", 32, Kind::Tailscale),
            at("2a02:9130:1:2::7", 64, Kind::Lan),
        ];
        let net = Routes::new(&[
            ("0.0.0.0", 0, "192.168.4.20"),
            ("192.168.4.0", 24, "192.168.4.20"),
            ("100.64.0.0", 10, "100.101.1.1"),
            // Una red de casa que otro equipo comparte por Tailscale.
            ("192.168.50.0", 24, "100.101.1.1"),
            ("::", 0, "2a02:9130:1:2::7"),
        ]);
        assert_eq!(goes(&net, &list, "192.168.4.7"), Some(Via::Lan));
        assert_eq!(goes(&net, &list, "::ffff:192.168.4.7"), Some(Via::Lan));
        // Otro router de la casa.
        assert_eq!(goes(&net, &list, "192.168.45.7"), Some(Via::Lan));
        assert_eq!(goes(&net, &list, "192.168.50.7"), Some(Via::Tailscale));
        assert_eq!(goes(&net, &list, "100.101.1.2"), Some(Via::Tailscale));
        assert_eq!(goes(&net, &list, "81.40.1.2"), Some(Via::Internet));
        assert_eq!(goes(&net, &list, "2a02:9130:1:2::9"), Some(Via::Lan));
        assert_eq!(goes(&net, &list, "2a02:ffff::9"), Some(Via::Internet));
        // Lo que entró por el túnel va por el túnel, aunque la respuesta pudiera salir por otro lado.
        let back = SocketAddr::from(([192, 168, 4, 7], 47821));
        assert_eq!(via(&net, &list, back, Some("::ffff:100.101.1.1".parse().unwrap())), Some(Via::Tailscale));
    }

    #[test]
    fn private_addresses_are_not_called_through_the_wrong_network() {
        let known = [
            spot("192.168.4.7:47821", false),
            spot("100.101.1.2:47821", true),
            spot("10.8.0.2:47821", true),
            spot("192.168.4.7:47821", false),
        ];
        let addrs = |net: &Routes, list: &[Interface]| -> Vec<_> {
            paths(net, list, &known, 47821).iter().map(|p| (p.addr.ip().to_string(), p.via, p.near)).collect()
        };
        // En la calle, con datos y sin túnel: a ninguna parte.
        let street = [at("100.70.1.1", 30, Kind::Cellular)];
        assert_eq!(addrs(&Routes::new(&[("0.0.0.0", 0, "100.70.1.1")]), &street), []);
        // En la wifi de otro sitio, sin túnel: las del túnel no se prueban en ella.
        let cafe = [at("172.20.0.9", 16, Kind::Lan)];
        assert_eq!(
            addrs(&Routes::new(&[("0.0.0.0", 0, "172.20.0.9")]), &cafe),
            [("192.168.4.7".to_owned(), Via::Lan, false)]
        );
        // En casa, con Tailscale abierto.
        let home = [at("192.168.4.20", 24, Kind::Lan), at("100.101.1.1", 32, Kind::Tailscale)];
        let net = Routes::new(&[("0.0.0.0", 0, "192.168.4.20"), ("100.64.0.0", 10, "100.101.1.1")]);
        assert_eq!(
            addrs(&net, &home),
            [("192.168.4.7".to_owned(), Via::Lan, true), ("100.101.1.2".to_owned(), Via::Tailscale, false)]
        );
        // Nunca a sí mismo.
        assert_eq!(paths(&net, &home, &[spot("192.168.4.20:47821", false)], 47821), []);
    }

    #[test]
    fn a_vpn_that_hides_the_home_network_is_noticed() {
        let list = [at("192.168.4.20", 24, Kind::Lan), at("10.5.0.2", 32, Kind::Vpn)];
        let all = Routes::new(&[("0.0.0.0", 0, "10.5.0.2")]);
        assert!(lan_hidden(&all, &list), "se queda con todo");
        let mut spared = Routes::new(&[("0.0.0.0", 0, "10.5.0.2"), ("192.168.4.0", 24, "192.168.4.20")]);
        assert!(!lan_hidden(&spared, &list), "respeta la red local");
        spared.1 = true;
        assert!(lan_hidden(&spared, &list), "la bloquea con un cortafuegos");
        // Tailscale solo se queda con lo suyo.
        let mut mesh = Routes::new(&[("0.0.0.0", 0, "192.168.4.20"), ("100.64.0.0", 10, "10.5.0.2")]);
        mesh.1 = true;
        assert!(!lan_hidden(&mesh, &list));
    }

    #[test]
    fn the_real_network_answers() {
        let list = System.interfaces();
        assert!(list.iter().any(|i| i.ip.is_loopback() && i.kind == Kind::Inner), "{list:?}");
        let here: SocketAddr = ([127, 0, 0, 1], 9).into();
        assert_eq!(System.source(here), Some(here.ip()));
        assert_eq!(via(&System, &list, here, None), Some(Via::Lan));
    }
}
