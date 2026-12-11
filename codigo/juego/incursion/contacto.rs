use glam::{Vec2, Vec3};

pub const FACTOR_DE_ROCE: f32 = 1.05;
pub const FACTOR_DE_PROFUNDIDAD: f32 = 0.65;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Contacto {
    Golpe(Vec2),
    Roce,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Caja {
    pub centro: Vec3,
    pub mitad: Vec3,
}

impl Caja {
    pub fn contacto(&self, separacion: Vec3, radio: f32, factor: Vec3) -> Option<Contacto> {
        let distancia = separacion.abs();
        let golpe = self.mitad * factor + Vec3::splat(radio);
        if distancia.cmple(golpe).all() {
            return Some(Contacto::Golpe(separacion.truncate().normalize_or(Vec2::X)));
        }
        let roce = self.mitad * FACTOR_DE_ROCE + Vec3::splat(radio);
        distancia.cmple(roce).all().then_some(Contacto::Roce)
    }
}

pub fn distancia_en_z(anterior: f32, actual: f32, lugar: f32) -> f32 {
    let (cerca, lejos) = if anterior < actual {
        (anterior, actual)
    } else {
        (actual, anterior)
    };
    if lugar >= cerca && lugar <= lejos {
        0.0
    } else {
        (lugar - cerca).abs().min((lugar - lejos).abs())
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Marcas {
    pub ya_golpeo: bool,
    pub ya_rozo: bool,
}

impl Marcas {
    pub fn filtrar(&mut self, contacto: Option<Contacto>) -> Option<Contacto> {
        match contacto? {
            Contacto::Golpe(alejamiento) if !self.ya_golpeo => {
                self.ya_golpeo = true;
                Some(Contacto::Golpe(alejamiento))
            }
            Contacto::Roce if !self.ya_rozo && !self.ya_golpeo => {
                self.ya_rozo = true;
                Some(Contacto::Roce)
            }
            _ => None,
        }
    }
}
