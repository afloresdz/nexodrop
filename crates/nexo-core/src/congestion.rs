//! Cuánto enviar a la vez. Cubic, el de siempre, da por hecho que perder un paquete es que la red está llena y frena un
//! 30 %. Por wifi se pierden paquetes sueltos con la red libre: con uno de cada diez mil, ya no pasa de la mitad.

use std::{any::Any, sync::Arc, time::{Duration, Instant}};

use quinn::congestion::{Controller, ControllerFactory, Cubic, CubicConfig};
use quinn_proto::RttEstimator;

/// Espera en cola a partir de la que una pérdida sí es de una red llena.
const QUEUE: Duration = Duration::from_millis(10);
/// Uno de cada tantos paquetes perdidos es demasiado, haya cola o no.
const TOO_MANY: u64 = 50;
/// Cuánto se mira hacia atrás para contar las pérdidas.
const MEMORY: u64 = 8 << 20;
/// Pérdidas que no llegan a decir nada: con pocos datos, dos seguidas pueden ser casualidad.
const CHANCE: u64 = 4 * 1452;

/// Cubic, salvo que no frena por pérdidas sueltas cuando los paquetes llegan sin esperar.
#[derive(Clone)]
pub(crate) struct Calm {
    cubic: Cubic,
    wait: Duration,
    acked: u64,
    lost: u64,
}

impl Calm {
    /// Si la pérdida no dice nada de la red. Sin bytes perdidos, quien avisa de que está llena es la propia red.
    fn stray(&self, lost: u64) -> bool {
        lost > 0 && self.wait < QUEUE && self.lost <= self.acked / TOO_MANY + CHANCE
    }
}

impl Controller for Calm {
    fn on_ack(&mut self, now: Instant, sent: Instant, bytes: u64, app_limited: bool, rtt: &RttEstimator) {
        self.wait = rtt.get().saturating_sub(rtt.min());
        self.acked += bytes;
        if self.acked > MEMORY {
            self.acked /= 2;
            self.lost /= 2;
        }
        self.cubic.on_ack(now, sent, bytes, app_limited, rtt);
    }

    fn on_congestion_event(&mut self, now: Instant, sent: Instant, persistent: bool, lost: u64) {
        self.lost += lost;
        if persistent || !self.stray(lost) {
            self.lost = 0; // ya se va a frenar por ellas
            self.cubic.on_congestion_event(now, sent, persistent, lost);
        }
    }

    fn on_mtu_update(&mut self, mtu: u16) {
        self.cubic.on_mtu_update(mtu);
    }

    fn window(&self) -> u64 {
        self.cubic.window()
    }

    fn clone_box(&self) -> Box<dyn Controller> {
        Box::new(self.clone())
    }

    fn initial_window(&self) -> u64 {
        self.cubic.initial_window()
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

pub(crate) struct CalmConfig;

impl ControllerFactory for CalmConfig {
    fn build(self: Arc<Self>, now: Instant, mtu: u16) -> Box<dyn Controller> {
        let cubic = Cubic::new(Arc::new(CubicConfig::default()), now, mtu);
        Box::new(Calm { cubic, wait: Duration::ZERO, acked: 0, lost: 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACKET: u64 = 1452;

    /// Cuánto queda de la ventana tras perder `lost` bytes en una red con esa espera y esos bytes ya entregados.
    fn after(wait: u64, acked: u64, lost: u64, persistent: bool) -> f64 {
        let now = Instant::now();
        let cubic = Cubic::new(Arc::new(CubicConfig::default().initial_window(1 << 20).clone()), now, PACKET as u16);
        let mut calm = Calm { cubic, wait: Duration::from_millis(wait), acked, lost: 0 };
        let before = calm.window();
        calm.on_congestion_event(now, now, persistent, lost);
        calm.window() as f64 / before as f64
    }

    #[test]
    fn a_stray_loss_does_not_slow_down() {
        assert_eq!(after(2, 4 << 20, PACKET, false), 1.0);
    }

    #[test]
    fn a_full_network_does() {
        assert!(after(30, 4 << 20, PACKET, false) < 0.75, "los paquetes esperan en cola");
        assert!(after(2, 4 << 20, 200 << 10, false) < 0.75, "se pierden demasiados");
        assert!(after(2, 4 << 20, 0, false) < 0.75, "lo dice la propia red");
        assert!(after(2, 4 << 20, PACKET, true) < 0.1, "no llega nada");
    }
}
