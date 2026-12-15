mod gestos_del_piloto;
mod propulsion;
#[cfg(test)]
mod pruebas;

use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

pub use gestos_del_piloto::GestoDelPiloto;
use gestos_del_piloto::GestosDelPiloto;
use propulsion::{Soplo, componer_la_propulsion};

use super::modelos::Modelos;
use super::resaltes::RESALTE_ALIADO;
use crate::motor::Escena;
use crate::utilidades::factor_de_suavizado;

const ASIENTO: Vec3 = Vec3::new(0.001, 0.065, -0.035);
const TAMANIO_DEL_PILOTO: f32 = 0.519;
const EJE_DE_LA_HELICE: Vec3 = Vec3::new(0.0, 0.084, -0.35);
const DIAMETRO_DE_LA_HELICE: f32 = 0.47;
const VUELTAS_AL_RALENTI: f32 = 1.6;
const VUELTAS_A_FONDO: f32 = 5.4;
const AGILIDAD_DEL_MOTOR: f32 = 2.4;
const CABECEO_AL_ACELERAR: f32 = 0.16;
const EMPUJE_DE_CRUCERO: f32 = 0.5;

pub struct Garza {
    gestos: GestosDelPiloto,
    empuje: f32,
    giro: f32,
    tiempo: f32,
}

impl Default for Garza {
    fn default() -> Self {
        Self {
            gestos: GestosDelPiloto::default(),
            empuje: EMPUJE_DE_CRUCERO,
            giro: 0.0,
            tiempo: 0.0,
        }
    }
}

impl Garza {
    pub fn actualizar(&mut self, gesto: GestoDelPiloto, empuje: f32, delta: f32) {
        self.gestos.actualizar(gesto, delta);
        self.empuje += (empuje - self.empuje) * factor_de_suavizado(AGILIDAD_DEL_MOTOR, delta);
        let vueltas = VUELTAS_AL_RALENTI + (VUELTAS_A_FONDO - VUELTAS_AL_RALENTI) * self.empuje;
        self.giro = (self.giro + vueltas * TAU * delta).rem_euclid(TAU);
        self.tiempo += delta;
    }

    pub fn cabeceo(&self) -> f32 {
        (self.empuje - EMPUJE_DE_CRUCERO) * CABECEO_AL_ACELERAR
    }

    pub fn componer(&self, nave: Mat4, modelos: &Modelos, escena: &mut Escena) {
        escena.agregar_resaltado(modelos.garza, nave, RESALTE_ALIADO);
        escena.agregar_resaltado(modelos.helice, self.helice(nave), RESALTE_ALIADO);
        escena.agregar_animado(modelos.mateo, piloto_en(nave), self.gestos.actuacion());
        let soplo = Soplo {
            nave,
            eje: EJE_DE_LA_HELICE,
            radio: DIAMETRO_DE_LA_HELICE * 0.5,
            empuje: self.empuje,
            giro: self.giro,
            tiempo: self.tiempo,
        };
        componer_la_propulsion(&soplo, escena);
    }

    fn helice(&self, nave: Mat4) -> Mat4 {
        nave * Mat4::from_translation(EJE_DE_LA_HELICE)
            * Mat4::from_rotation_z(self.giro)
            * Mat4::from_scale(Vec3::splat(DIAMETRO_DE_LA_HELICE))
    }
}

fn piloto_en(nave: Mat4) -> Mat4 {
    nave * Mat4::from_translation(ASIENTO) * Mat4::from_scale(Vec3::splat(TAMANIO_DEL_PILOTO))
}
