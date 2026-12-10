use std::f32::consts::PI;

use glam::{EulerRot, Mat4, Vec2, Vec3};

use crate::utilidades::factor_de_suavizado;

const VELOCIDAD_MAXIMA: f32 = 10.0;
const RAPIDEZ_DE_RESPUESTA: f32 = 5.0;
const LIMITE_HORIZONTAL: f32 = 6.5;
const LIMITE_VERTICAL: f32 = 3.4;
const ALABEO_MAXIMO: f32 = 0.7;
const CABECEO_MAXIMO: f32 = 0.3;
const GUINIADA_MAXIMA: f32 = 0.25;
const TAMANIO: f32 = 2.8;
const GIRO_DEL_MODELO: f32 = PI;
const RITMO_DE_FLOTACION: f32 = 2.0;
const ALTURA_DE_FLOTACION: f32 = 0.08;

#[derive(Default)]
pub struct Nave {
    posicion: Vec2,
    velocidad: Vec2,
    tiempo_de_vuelo: f32,
}

impl Nave {
    pub fn actualizar(&mut self, direccion: Vec2, delta: f32) {
        let velocidad_deseada = direccion * VELOCIDAD_MAXIMA;
        let avance = factor_de_suavizado(RAPIDEZ_DE_RESPUESTA, delta);
        self.velocidad = self.velocidad.lerp(velocidad_deseada, avance);
        self.posicion += self.velocidad * delta;
        self.frenar_en_los_limites();
        self.tiempo_de_vuelo += delta;
    }

    pub fn posicion(&self) -> Vec2 {
        self.posicion
    }

    pub fn transformacion(&self) -> Mat4 {
        let empuje = self.velocidad / VELOCIDAD_MAXIMA;
        let flotacion = (self.tiempo_de_vuelo * RITMO_DE_FLOTACION).sin() * ALTURA_DE_FLOTACION;
        let lugar = Vec3::new(self.posicion.x, self.posicion.y + flotacion, 0.0);
        let actitud = Mat4::from_euler(
            EulerRot::YXZ,
            -empuje.x * GUINIADA_MAXIMA,
            empuje.y * CABECEO_MAXIMO,
            -empuje.x * ALABEO_MAXIMO,
        );
        Mat4::from_translation(lugar)
            * actitud
            * Mat4::from_rotation_y(GIRO_DEL_MODELO)
            * Mat4::from_scale(Vec3::splat(TAMANIO))
    }

    fn frenar_en_los_limites(&mut self) {
        let limite = Vec2::new(LIMITE_HORIZONTAL, LIMITE_VERTICAL);
        let dentro = self.posicion.clamp(-limite, limite);
        if dentro.x != self.posicion.x {
            self.velocidad.x = 0.0;
        }
        if dentro.y != self.posicion.y {
            self.velocidad.y = 0.0;
        }
        self.posicion = dentro;
    }
}

#[cfg(test)]
mod pruebas {
    use super::{LIMITE_HORIZONTAL, Nave};
    use glam::Vec2;

    #[test]
    fn la_nave_no_sale_del_limite() {
        let mut nave = Nave::default();
        for _ in 0..600 {
            nave.actualizar(Vec2::X, 1.0 / 60.0);
        }
        assert_eq!(nave.posicion().x, LIMITE_HORIZONTAL);
    }

    #[test]
    fn sin_direccion_la_nave_se_queda_quieta() {
        let mut nave = Nave::default();
        nave.actualizar(Vec2::ZERO, 0.5);
        assert_eq!(nave.posicion(), Vec2::ZERO);
    }
}
