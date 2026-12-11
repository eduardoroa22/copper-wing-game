use glam::{Vec2, Vec3};

use crate::motor::Camara;
use crate::utilidades::factor_de_suavizado;

pub const FONDO_VISIBLE: f32 = 3.0;

const SEGUIMIENTO: f32 = 0.88;
const RAPIDEZ_DE_SEGUIMIENTO: f32 = 3.2;
const DISTANCIA: f32 = 9.0;
const ALTURA: f32 = 2.0;
const DISTANCIA_DE_MIRA: f32 = 30.0;
const CAMPO_VISUAL_EN_GRADOS: f32 = 60.0;
const CAMPO_VISUAL_EXTRA_DEL_TURBO: f32 = 16.0;
const FUERZA_DE_SACUDIDA: f32 = 0.7;
const RAPIDEZ_DE_CALMA: f32 = 3.5;
const RITMO_DE_SACUDIDA: Vec2 = Vec2::new(61.0, 47.0);

#[derive(Default)]
pub struct Persecucion {
    centro: Vec2,
    sacudida: f32,
    tiempo: f32,
}

impl Persecucion {
    pub fn actualizar(&mut self, lugar_de_la_nave: Vec2, delta: f32) {
        self.tiempo += delta;
        let avance = factor_de_suavizado(RAPIDEZ_DE_SEGUIMIENTO, delta);
        self.centro = self.centro.lerp(lugar_de_la_nave * SEGUIMIENTO, avance);
        self.sacudida -= self.sacudida * factor_de_suavizado(RAPIDEZ_DE_CALMA, delta);
    }

    pub fn sacudir(&mut self, fuerza: f32) {
        self.sacudida = self.sacudida.max(fuerza);
    }

    pub fn centro(&self) -> Vec2 {
        self.centro
    }

    pub fn tiempo(&self) -> f32 {
        self.tiempo
    }

    pub fn camara(&self, turbo: f32) -> Camara {
        let temblor = Vec2::new(
            (self.tiempo * RITMO_DE_SACUDIDA.x).sin(),
            (self.tiempo * RITMO_DE_SACUDIDA.y).cos(),
        ) * self.sacudida
            * FUERZA_DE_SACUDIDA;
        let centro = (self.centro + temblor).extend(0.0);
        let campo_visual = CAMPO_VISUAL_EN_GRADOS + CAMPO_VISUAL_EXTRA_DEL_TURBO * turbo;
        Camara {
            posicion: centro + Vec3::new(0.0, ALTURA, DISTANCIA),
            objetivo: centro + Vec3::new(0.0, 0.0, -DISTANCIA_DE_MIRA),
            campo_visual: campo_visual.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 1200.0,
        }
    }
}
