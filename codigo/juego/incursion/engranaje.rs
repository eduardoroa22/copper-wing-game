use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec2, Vec3};

use super::contacto::{Contacto, FACTOR_DE_ROCE, Marcas, distancia_en_z};
use crate::juego::trampa::Trampa;

pub const RADIO_DEL_ENGRANAJE: f32 = 25.0;
pub const RADIO_DEL_EJE: f32 = 4.5;
pub const HUECO_VISUAL: f32 = 105.0 * PI / 180.0;
pub const HUECO_LOGICO: f32 = HUECO_VISUAL + 18.0 * PI / 180.0;
pub const IMPACTOS_PARA_FRENAR: u32 = 8;
pub const FRENO_DEL_EJE: f32 = 0.25;
pub const FACTOR_DEL_EJE: f32 = 0.70;
pub const GROSOR_DEL_ENGRANAJE: f32 = 3.0;
const ALCANCE_DE_LOS_DIENTES: f32 = 28.5;

#[derive(Clone, Copy, Debug)]
pub struct Engranaje {
    pub z: f32,
    z_anterior: f32,
    angulo: f32,
    velocidad: f32,
    impactos: u32,
    atascado: bool,
    destello: f32,
    marcas: Marcas,
}

impl Engranaje {
    pub fn nuevo(z: f32, angulo: f32, velocidad: f32) -> Self {
        Self {
            z,
            z_anterior: z,
            angulo,
            velocidad,
            impactos: 0,
            atascado: false,
            destello: 0.0,
            marcas: Marcas::default(),
        }
    }

    pub fn avanzar(&mut self, recorrido: f32, delta: f32) {
        self.z_anterior = self.z;
        self.z += recorrido;
        self.destello = (self.destello - delta * 4.0).max(0.0);
        if !self.atascado {
            self.angulo = (self.angulo + self.velocidad() * delta).rem_euclid(TAU);
        }
    }

    pub fn centro(&self) -> Vec3 {
        Vec3::new(0.0, 0.0, self.z)
    }

    pub fn esta_atascado(&self) -> bool {
        self.atascado
    }

    pub fn esta_frenado(&self) -> bool {
        self.impactos >= IMPACTOS_PARA_FRENAR
    }

    pub fn velocidad(&self) -> f32 {
        if self.esta_frenado() {
            self.velocidad * FRENO_DEL_EJE
        } else {
            self.velocidad
        }
    }

    pub fn destello(&self) -> f32 {
        self.destello
    }

    #[cfg(test)]
    pub fn angulo_del_hueco_dentro_de(&self, segundos: f32) -> f32 {
        if self.atascado {
            return self.angulo;
        }
        self.angulo + self.velocidad() * segundos
    }

    pub fn trabar_si(&mut self, trampa: Option<Trampa>) -> bool {
        let Some(trampa) = trampa else {
            return false;
        };
        let separacion = self.centro() - trampa.centro;
        let plano = (separacion.truncate().length() - RADIO_DEL_ENGRANAJE * 0.6).max(0.0);
        let alcanza = Vec2::new(plano, separacion.z).length() <= trampa.radio;
        let traba = alcanza && !self.atascado && trampa.radio > 1.0;
        self.atascado |= traba;
        traba
    }

    pub fn recibir_en_el_eje(&mut self, punto: Vec3, radio: f32) -> Option<bool> {
        let en_el_eje = punto.truncate().length() <= RADIO_DEL_EJE + radio;
        if !en_el_eje || (punto.z - self.z).abs() > GROSOR_DEL_ENGRANAJE * 1.5 {
            return None;
        }
        self.impactos += 1;
        self.destello = 1.0;
        Some(self.impactos == IMPACTOS_PARA_FRENAR)
    }

    pub fn absorbe(&self, punto: Vec3) -> bool {
        let cerca = (punto.z - self.z).abs() <= GROSOR_DEL_ENGRANAJE * 1.5;
        let plano = punto.truncate();
        let distancia = plano.length();
        cerca && distancia <= RADIO_DEL_ENGRANAJE && !self.en_el_hueco(plano, 0.0, HUECO_VISUAL)
    }

    pub fn contacto(&mut self, lugar: Vec3, radio: f32) -> Option<Contacto> {
        let dz = distancia_en_z(self.z_anterior, self.z, lugar.z);
        if dz > GROSOR_DEL_ENGRANAJE * 0.5 * FACTOR_DE_ROCE + radio {
            return None;
        }
        let plano = lugar.truncate();
        let distancia = plano.length();
        let afuera = plano.normalize_or(Vec2::Y);
        let contacto = if distancia <= RADIO_DEL_EJE * FACTOR_DEL_EJE + radio {
            Some(Contacto::Golpe(afuera))
        } else if distancia <= RADIO_DEL_EJE * FACTOR_DE_ROCE + radio {
            Some(Contacto::Roce)
        } else if self.atascado
            || distancia >= ALCANCE_DE_LOS_DIENTES + radio
            || self.en_el_hueco(plano, radio, HUECO_VISUAL)
        {
            None
        } else if self.en_el_hueco(plano, radio, HUECO_LOGICO) {
            Some(Contacto::Roce)
        } else {
            Some(Contacto::Golpe(Vec2::from_angle(self.angulo)))
        };
        self.marcas.filtrar(contacto)
    }

    pub fn forma(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_rotation_z(self.angulo), self.centro())
    }

    fn en_el_hueco(&self, plano: Vec2, radio: f32, abertura: f32) -> bool {
        let distancia = plano.length().max(0.001);
        let desvio = (plano.to_angle() - self.angulo + PI).rem_euclid(TAU) - PI;
        let margen = (radio / distancia).min(1.0).asin();
        desvio.abs() + margen <= abertura * 0.5
    }
}
