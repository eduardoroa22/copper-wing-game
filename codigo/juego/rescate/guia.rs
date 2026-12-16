use glam::{Vec2, Vec3};

use super::{Estado, Rescate};

pub const DURACION_DE_LA_GUIA: f32 = 24.0;
const PUESTO: Vec3 = Vec3::new(13.0, -14.0, -46.0);
const VAIVEN: Vec2 = Vec2::new(5.0, 2.4);
const RITMO: Vec2 = Vec2::new(0.8, 1.1);
const LADO_OCUPADO: f32 = 4.0;

impl Rescate {
    pub fn guiar(&mut self) {
        *self = Self {
            estado: Estado::Guia,
            ..Self::default()
        };
    }

    pub(super) fn puesto_de_guia(&self, nave: Vec2) -> Vec3 {
        let lado = if nave.x > LADO_OCUPADO { -1.0 } else { 1.0 };
        let fase = RITMO * self.tiempo;
        let vaiven = Vec2::new(fase.x.sin(), fase.y.sin()) * VAIVEN;
        PUESTO * Vec3::new(lado, 1.0, 1.0) + vaiven.extend(0.0)
    }
}
