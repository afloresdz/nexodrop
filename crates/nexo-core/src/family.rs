//! La familia: los equipos de una misma persona. Uno nuevo se empareja con cualquiera de ellos y los demás lo
//! reconocen; al quitarlo en uno deja de tener acceso en todos.
//!
//! No hay ninguno que mande. Cada uno guarda la lista entera y la cuenta a los demás al conectarse y cuando cambia.
//! Cada alta y cada baja lleva una marca mayor que todas las que conoce quien la hace: gana la más alta y, a igualdad,
//! la baja. Así todas las listas acaban iguales, sea cual sea el orden en que lleguen.

use std::{
    collections::{BTreeMap, BTreeSet},
    net::SocketAddr,
};

use serde::{Deserialize, Serialize};

use crate::{
    identity::DeviceId,
    network::Spot,
    protocol::{Form, Platform},
};

/// Una lista más larga no es de una persona.
pub(crate) const MAX_RELATIVES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Member {
    pub at: u64,
    /// Quién lo trajo; él mismo si empezó la familia.
    pub by: DeviceId,
    /// Se quitó. Se recuerda para que no vuelva por medio de quien aún no se ha enterado.
    pub gone: bool,
}

/// Un miembro tal como se cuenta a los demás: con lo necesario para dibujarlo y encontrarlo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Relative {
    pub id: DeviceId,
    pub member: Member,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub platform: Platform,
    #[serde(default)]
    pub form: Form,
    #[serde(default)]
    pub look: String,
    /// Solo para las versiones que no conocen `spots`.
    #[serde(default)]
    pub addr: Option<SocketAddr>,
    /// En qué direcciones escucha y desde cuándo, según él mismo.
    #[serde(default)]
    pub spots: Vec<Spot>,
    #[serde(default)]
    pub spots_at: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Family(BTreeMap<DeviceId, Member>);

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Changes {
    pub joined: Vec<DeviceId>,
    pub left: Vec<DeviceId>,
    /// Alguien ha quitado este equipo.
    pub expelled: bool,
    /// Había algo nuevo que contar a los demás.
    pub any: bool,
}

impl Family {
    pub fn has(&self, id: DeviceId) -> bool {
        self.0.get(&id).is_some_and(|m| !m.gone)
    }

    pub fn removed(&self, id: DeviceId) -> bool {
        self.0.get(&id).is_some_and(|m| m.gone)
    }

    pub fn iter(&self) -> impl Iterator<Item = (DeviceId, Member)> + '_ {
        self.0.iter().map(|(id, m)| (*id, *m))
    }

    pub fn others(&self, me: DeviceId) -> impl Iterator<Item = DeviceId> + '_ {
        self.iter().filter(move |(id, m)| *id != me && !m.gone).map(|(id, _)| id)
    }

    /// Marca de este equipo, o 0 si no está en ninguna familia.
    pub fn mark(&self, me: DeviceId) -> u64 {
        self.0.get(&me).filter(|m| !m.gone).map_or(0, |m| m.at)
    }

    /// Una marca mayor que todas las conocidas. Parte de la hora, para que casi siempre lo sea también de las que no.
    pub fn clock(&self, now: u64) -> u64 {
        self.0.values().map(|m| m.at.saturating_add(1)).fold(now, u64::max)
    }

    /// Las dos personas han dicho que el otro equipo es suyo. `at` es la misma marca en los dos lados y `theirs`, la
    /// que ya tenía el otro en su familia.
    pub fn join(&mut self, me: DeviceId, peer: DeviceId, at: u64, theirs: u64) {
        let mine = self.mark(me);
        if mine == 0 {
            self.0.insert(me, Member { at, by: if theirs == 0 { me } else { peer }, gone: false });
        }
        let by = if mine == 0 { peer } else { me };
        if theirs == 0 || self.removed(peer) {
            self.0.insert(peer, Member { at, by, gone: false });
        } else if !self.has(peer) {
            // Su marca se respeta: si otro lo quitó sin que este equipo lo sepa, la baja tiene que seguir ganando.
            self.0.insert(peer, Member { at: theirs, by, gone: false });
        }
    }

    pub fn remove(&mut self, id: DeviceId, by: DeviceId, now: u64) {
        let at = self.clock(now);
        self.0.insert(id, Member { at, by, gone: true });
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Junta la lista de `from`, que ya es de la familia, con la propia.
    pub fn merge(&mut self, me: DeviceId, from: DeviceId, theirs: &[(DeviceId, Member)], now: u64) -> Changes {
        let before = self.clone();
        let news: Vec<_> = theirs
            .iter()
            // Nadie responde por sí mismo: de su propia entrada solo se cree la despedida.
            .filter(|(id, m)| m.gone || *id != from)
            .filter(|(id, m)| before.0.get(id).is_none_or(|k| (m.at, m.gone) > (k.at, k.gone)))
            .collect();

        // Un equipo que ya estaba quitado no puede traer a otros, ni volver de la mano de ellos.
        let mut refused = BTreeSet::new();
        loop {
            let more: Vec<_> = news
                .iter()
                .filter(|(id, m)| !m.gone && !before.has(*id) && !refused.contains(id))
                .filter(|(_, m)| before.removed(m.by) || refused.contains(&m.by))
                .map(|(id, _)| *id)
                .collect();
            if more.is_empty() {
                break;
            }
            refused.extend(more);
        }

        for (id, m) in &news {
            self.0.insert(*id, *m);
        }
        for id in refused {
            let by = self.0[&id].by;
            self.remove(id, by, now);
        }

        let touched = || news.iter().map(|(id, _)| *id).filter(|id| *id != me);
        Changes {
            joined: touched().filter(|id| self.has(*id) && !before.has(*id)).collect(),
            left: touched().filter(|id| !self.has(*id) && before.has(*id)).collect(),
            expelled: before.has(me) && self.removed(me),
            any: !news.is_empty(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u8) -> DeviceId {
        format!("{n:02x}").repeat(32).parse().unwrap()
    }

    /// Un equipo de mentira: su identificador y su lista.
    struct Dev(DeviceId, Family);

    fn dev(n: u8) -> Dev {
        Dev(id(n), Family::default())
    }

    fn pair(a: &mut Dev, b: &mut Dev, now: u64) {
        let at = a.1.clock(now).max(b.1.clock(now));
        let (ma, mb) = (a.1.mark(a.0), b.1.mark(b.0));
        a.1.join(a.0, b.0, at, mb);
        b.1.join(b.0, a.0, at, ma);
        meet(a, b);
    }

    fn meet(a: &mut Dev, b: &mut Dev) {
        for _ in 0..2 {
            hear(b, a);
            hear(a, b);
        }
    }

    /// Lo que hace el motor: solo se escucha a quien se tiene por miembro.
    fn hear(to: &mut Dev, from: &Dev) -> Changes {
        if !to.1.has(from.0) {
            return Changes::default();
        }
        let list: Vec<_> = from.1.iter().collect();
        to.1.merge(to.0, from.0, &list, 0)
    }

    fn alive(d: &Dev) -> Vec<DeviceId> {
        d.1.iter().filter(|(_, m)| !m.gone).map(|(id, _)| id).collect()
    }

    #[test]
    fn pairing_with_one_is_pairing_with_all() {
        let (mut movil, mut tablet, mut mac) = (dev(1), dev(2), dev(3));
        pair(&mut movil, &mut tablet, 100);
        pair(&mut mac, &mut movil, 200);
        meet(&mut movil, &mut tablet);
        for d in [&movil, &tablet, &mac] {
            assert_eq!(alive(d), [id(1), id(2), id(3)]);
        }
    }

    #[test]
    fn two_families_become_one() {
        let mut d: Vec<_> = (1..=4).map(dev).collect();
        let [a, b, c, e] = &mut d[..] else { unreachable!() };
        pair(a, b, 100);
        pair(c, e, 900);
        pair(a, c, 300);
        meet(a, b);
        meet(c, e);
        assert!(d.iter().all(|x| alive(x).len() == 4));
    }

    #[test]
    fn a_removed_device_is_out_everywhere_even_with_clocks_that_disagree() {
        let (mut a, mut b, mut c) = (dev(1), dev(2), dev(3));
        pair(&mut a, &mut b, 9_000_000);
        pair(&mut a, &mut c, 5);
        meet(&mut a, &mut b);
        // C tiene el reloj muy atrasado y aun así su baja vale.
        c.1.remove(id(2), id(3), 5);
        assert_eq!(hear(&mut a, &c).left, [id(2)]);
        assert!(hear(&mut b, &a).expelled);
        // B sigue contando su lista vieja: nadie la escucha ya, y si la oyeran no cambiaría nada.
        let old: Vec<_> = b.1.iter().map(|(id, m)| (id, Member { gone: false, ..m })).collect();
        a.1.merge(a.0, b.0, &old, 0);
        assert!(!a.1.has(id(2)) && !c.1.has(id(2)));
    }

    #[test]
    fn it_can_come_back_if_someone_pairs_it_again() {
        let (mut a, mut b, mut c) = (dev(1), dev(2), dev(3));
        pair(&mut a, &mut b, 100);
        pair(&mut a, &mut c, 200);
        a.1.remove(id(2), id(1), 300);
        meet(&mut a, &mut c);
        // Da igual si B se había enterado o no.
        pair(&mut c, &mut b, 50);
        meet(&mut a, &mut c);
        assert!([&a, &b, &c].iter().all(|d| alive(d).len() == 3));
    }

    /// Un móvil robado, ya quitado en A, se empareja con otro equipo del ladrón y entre los dos convencen a D, que
    /// todavía no lo sabía. Cuando D habla con A, los dos quedan fuera.
    #[test]
    fn a_removed_device_cannot_bring_friends_nor_return_with_them() {
        let (mut a, mut robado, mut d, mut ladron) = (dev(1), dev(2), dev(3), dev(4));
        pair(&mut a, &mut robado, 100);
        pair(&mut a, &mut d, 200);
        meet(&mut a, &mut robado);
        meet(&mut d, &mut robado);
        a.1.remove(id(2), id(1), 300);

        pair(&mut robado, &mut ladron, 400);
        meet(&mut robado, &mut d);
        assert!(d.1.has(id(4)), "D aún no lo sabe");
        // Una app modificada puede además darse una marca más alta.
        ladron.1.0.insert(id(2), Member { at: 1 << 50, by: id(4), gone: false });
        meet(&mut ladron, &mut d);

        meet(&mut a, &mut d);
        meet(&mut a, &mut d);
        for x in [&a, &d] {
            assert_eq!(alive(x), [id(1), id(3)], "{:?}", x.1);
        }
    }

    /// Cambiar de móvil: lo que trajo el viejo se queda.
    #[test]
    fn what_a_removed_device_brought_before_stays() {
        let (mut viejo, mut mac, mut tablet, mut nuevo) = (dev(1), dev(2), dev(3), dev(4));
        pair(&mut viejo, &mut mac, 100);
        pair(&mut viejo, &mut tablet, 200);
        meet(&mut viejo, &mut mac);
        mac.1.remove(id(1), id(2), 300);
        pair(&mut mac, &mut nuevo, 400);
        assert_eq!(alive(&nuevo), [id(2), id(3), id(4)]);
        meet(&mut nuevo, &mut tablet);
        meet(&mut mac, &mut tablet);
        assert!([&mac, &tablet, &nuevo].iter().all(|d| alive(d) == [id(2), id(3), id(4)]));
    }

    /// Se fue sin que A se enterara, y se vuelve a emparejar justo con A.
    #[test]
    fn coming_back_through_someone_who_never_knew_it_had_left() {
        let (mut a, mut b, mut c) = (dev(1), dev(2), dev(3));
        pair(&mut a, &mut b, 100);
        pair(&mut a, &mut c, 200);
        meet(&mut a, &mut b);
        b.1.remove(id(2), id(2), 300);
        hear(&mut c, &b);
        b.1.clear();
        pair(&mut b, &mut a, 400);
        meet(&mut a, &mut c);
        assert!([&a, &b, &c].iter().all(|d| alive(d).len() == 3));
    }

    #[test]
    fn whoever_leaves_says_goodbye() {
        let (mut a, mut b) = (dev(1), dev(2));
        pair(&mut a, &mut b, 100);
        b.1.remove(id(2), id(2), 200);
        assert_eq!(hear(&mut a, &b).left, [id(2)]);
        assert_eq!(a.1.others(id(1)).count(), 0);
    }
}
