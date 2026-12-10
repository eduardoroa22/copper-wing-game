use glam::Vec3;

#[derive(Clone, Copy)]
pub struct Trampa {
    pub centro: Vec3,
    pub radio: f32,
}

impl Trampa {
    pub fn contiene(&self, punto: Vec3) -> bool {
        self.centro.distance_squared(punto) <= self.radio * self.radio
    }
}

pub fn atrapa(trampa: Option<Trampa>, punto: Vec3) -> bool {
    trampa.is_some_and(|trampa| trampa.contiene(punto))
}

#[cfg(test)]
mod pruebas {
    use super::{Trampa, atrapa};
    use glam::Vec3;

    #[test]
    fn solo_atrapa_lo_que_esta_dentro_del_radio() {
        let trampa = Some(Trampa {
            centro: Vec3::NEG_Z * 60.0,
            radio: 20.0,
        });
        assert!(atrapa(trampa, Vec3::new(5.0, 5.0, -55.0)));
        assert!(!atrapa(trampa, Vec3::ZERO));
        assert!(!atrapa(None, Vec3::NEG_Z * 60.0));
    }
}
