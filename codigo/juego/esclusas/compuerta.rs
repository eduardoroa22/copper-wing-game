use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec2, Vec3};

use crate::utilidades::factor_de_suavizado;

pub const GOLPES_PARA_ABRIR: u32 = 4;
pub const RADIO_DE_LA_RUEDA: f32 = 4.2;
pub const FONDO_DE_LA_PLANCHA: f32 = 2.2;
pub const MEDIO_CAMPO: f32 = 46.0;
const BORDE_POR_ARRIBA: f32 = 1.0;
const BORDE_POR_ABAJO: f32 = -3.0;
const DISTANCIA_DE_LA_RUEDA: f32 = 6.5;
const ADELANTO_DE_LA_RUEDA: f32 = 2.4;
const RECORRIDO_AL_ABRIR: f32 = 62.0;
const AGILIDAD_AL_ABRIR: f32 = 1.5;
const AMPLITUD_DEL_VAIVEN: f32 = 5.5;
const PERIODO_DEL_VAIVEN: f32 = 2.6;
const GIRO_POR_GOLPE: f32 = 1.4;
const GIRO_AL_ABRIR: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paso {
    PorArriba,
    PorAbajo,
}

impl Paso {
    pub fn sentido(self) -> f32 {
        match self {
            Self::PorArriba => 1.0,
            Self::PorAbajo => -1.0,
        }
    }

    fn borde(self) -> f32 {
        match self {
            Self::PorArriba => BORDE_POR_ARRIBA,
            Self::PorAbajo => BORDE_POR_ABAJO,
        }
    }
}

pub struct Compuerta {
    pub lejania: f32,
    pub paso: Paso,
    tiene_vaiven: bool,
    columna: f32,
    golpes: u32,
    apertura: f32,
    giro: f32,
    reloj: f32,
    ya_golpeo: bool,
}

impl Compuerta {
    pub fn nueva(lejania: f32, paso: Paso, tiene_vaiven: bool, columna: f32) -> Self {
        Self {
            lejania,
            paso,
            tiene_vaiven,
            columna,
            golpes: 0,
            apertura: 0.0,
            giro: 0.0,
            reloj: 0.0,
            ya_golpeo: false,
        }
    }

    pub fn actualizar(&mut self, avance: f32, delta: f32) {
        self.lejania += avance;
        self.reloj += delta;
        if self.esta_abierta() {
            self.apertura += (1.0 - self.apertura) * factor_de_suavizado(AGILIDAD_AL_ABRIR, delta);
            self.giro += GIRO_AL_ABRIR * (1.0 - self.apertura) * delta;
        }
    }

    pub fn esta_abierta(&self) -> bool {
        self.golpes >= GOLPES_PARA_ABRIR
    }

    pub fn borde(&self) -> f32 {
        let vaiven = if self.tiene_vaiven {
            (self.reloj * TAU / PERIODO_DEL_VAIVEN).sin() * AMPLITUD_DEL_VAIVEN
        } else {
            0.0
        };
        self.paso.borde() + vaiven - self.paso.sentido() * RECORRIDO_AL_ABRIR * self.apertura
    }

    pub fn tapa(&self, altura: f32, radio: f32) -> bool {
        (altura - self.borde()) * self.paso.sentido() < radio
    }

    pub fn rueda(&self) -> Vec3 {
        let altura = self.borde() - self.paso.sentido() * DISTANCIA_DE_LA_RUEDA;
        Vec3::new(self.columna, altura, self.lejania + ADELANTO_DE_LA_RUEDA)
    }

    pub fn girar_la_rueda(&mut self) -> bool {
        self.golpes += 1;
        self.giro += GIRO_POR_GOLPE;
        self.golpes == GOLPES_PARA_ABRIR
    }

    pub fn detiene(&self, punto: Vec3) -> bool {
        (punto.z - self.lejania).abs() <= FONDO_DE_LA_PLANCHA
            && punto.x.abs() <= MEDIO_CAMPO
            && self.tapa(punto.y, 0.0)
    }

    pub fn chocar_con(&mut self, nave: Vec2, radio: f32) -> Option<Vec3> {
        let toca = !self.ya_golpeo
            && self.lejania.abs() <= FONDO_DE_LA_PLANCHA
            && self.tapa(nave.y, radio);
        if !toca {
            return None;
        }
        self.ya_golpeo = true;
        Some(Vec3::Y * self.paso.sentido())
    }

    pub fn forma_de_la_plancha(&self) -> Mat4 {
        let vuelta = match self.paso {
            Paso::PorArriba => Quat::IDENTITY,
            Paso::PorAbajo => Quat::from_rotation_z(TAU * 0.5),
        };
        Mat4::from_rotation_translation(vuelta, Vec3::new(0.0, self.borde(), self.lejania))
    }

    pub fn forma_de_la_rueda(&self) -> Mat4 {
        Mat4::from_rotation_translation(Quat::from_rotation_z(self.giro), self.rueda())
    }
}
