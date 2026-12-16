use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use crate::utilidades::factor_de_suavizado;

const RAPIDEZ_DE_GIRO: f32 = 6.0;
const RAPIDEZ_DEL_ALABEO: f32 = 4.0;
const ALABEO_POR_GIRO: f32 = 0.35;
const ALABEO_MAXIMO: f32 = 0.9;
const CABECEO_MAXIMO: f32 = 0.7;
const DIRECCION_MINIMA: f32 = 0.05;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Actitud {
    pub guiniada: f32,
    pub cabeceo: f32,
    pub alabeo: f32,
}

fn angulo_mas_corto(desde: f32, hasta: f32) -> f32 {
    (hasta - desde + PI).rem_euclid(TAU) - PI
}

fn cabeceo_de(direccion: Vec3) -> f32 {
    let largo = direccion.length().max(DIRECCION_MINIMA);
    (-(direccion.y / largo).clamp(-1.0, 1.0).asin()).clamp(-CABECEO_MAXIMO, CABECEO_MAXIMO)
}

impl Actitud {
    pub fn hacia(direccion: Vec3) -> Self {
        Self {
            guiniada: direccion.x.atan2(direccion.z),
            cabeceo: cabeceo_de(direccion),
            alabeo: 0.0,
        }
    }

    pub fn seguir(&mut self, direccion: Vec3, alabeo_propio: f32, delta: f32) {
        if delta <= 0.0 {
            return;
        }
        let avance = factor_de_suavizado(RAPIDEZ_DE_GIRO, delta);
        let horizontal = direccion.x.hypot(direccion.z);
        let mut giro = 0.0;
        if horizontal > DIRECCION_MINIMA {
            giro = angulo_mas_corto(self.guiniada, direccion.x.atan2(direccion.z)) * avance;
            self.guiniada += giro;
        }
        self.cabeceo += (cabeceo_de(direccion) - self.cabeceo) * avance;
        let deseado =
            (alabeo_propio - giro / delta * ALABEO_POR_GIRO).clamp(-ALABEO_MAXIMO, ALABEO_MAXIMO);
        self.alabeo += (deseado - self.alabeo) * factor_de_suavizado(RAPIDEZ_DEL_ALABEO, delta);
    }

    pub fn rotacion(&self) -> Quat {
        Quat::from_rotation_y(self.guiniada)
            * Quat::from_rotation_x(self.cabeceo)
            * Quat::from_rotation_z(self.alabeo)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Actitud;
    use glam::Vec3;

    #[test]
    fn el_frente_del_modelo_mira_hacia_donde_va() {
        for rumbo in [
            Vec3::Z,
            Vec3::NEG_Z,
            Vec3::X,
            Vec3::new(-1.0, 0.3, -1.0).normalize(),
        ] {
            let frente = Actitud::hacia(rumbo).rotacion() * Vec3::Z;
            assert!(frente.dot(rumbo) > 0.9, "{rumbo:?} {frente:?}");
        }
    }

    #[test]
    fn al_dar_la_vuelta_gira_poco_a_poco_y_se_inclina() {
        let mut actitud = Actitud::hacia(Vec3::NEG_Z);
        actitud.seguir(Vec3::X, 0.0, 1.0 / 60.0);
        assert!(actitud.guiniada.abs() < 3.1 && actitud.alabeo.abs() > 0.0);
        for _ in 0..120 {
            actitud.seguir(Vec3::Z, 0.0, 1.0 / 60.0);
        }
        assert!((actitud.rotacion() * Vec3::Z).dot(Vec3::Z) > 0.99);
    }
}
