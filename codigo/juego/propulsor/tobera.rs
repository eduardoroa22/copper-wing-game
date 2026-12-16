use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

use super::super::brillos::de_la_tobera;
use crate::juego::hangar::Motor;
use crate::motor::{Escena, Pluma, Resplandor};

pub const TOBERA_DEL_MODELO: Vec3 = Vec3::new(0.0, -0.13, -0.42);
const HUNDIMIENTO: f32 = 0.03;
const RADIO_EXTERIOR: f32 = 0.15;
const LARGO_EXTERIOR: f32 = 0.8;
const LARGO_EXTRA_POR_EMPUJE: f32 = 0.25;
const RADIO_DEL_NUCLEO: f32 = 0.07;
const LARGO_DEL_NUCLEO: f32 = 0.32;
pub const COLOR_EXTERIOR: [f32; 3] = [0.1, 0.78, 0.7];
const COLOR_DEL_NUCLEO: [f32; 3] = [1.0, 0.98, 0.9];
const BRILLO_MINIMO: f32 = 0.75;
const RITMO_DEL_LATIDO: f32 = 6.5;
const FUERZA_DEL_LATIDO: f32 = 0.07;
const TURBULENCIA_EXTERIOR: f32 = 0.7;
const TURBULENCIA_DEL_NUCLEO: f32 = 0.35;
const ATENUACION_DEL_HALO: f32 = 0.7;
const TAMANIO_DE_REFERENCIA: f32 = 2.8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tobera {
    pub lugar: Vec3,
    pub atras: Vec3,
    pub derecha: Vec3,
    pub arriba: Vec3,
    pub tamanio: f32,
    pub color: [f32; 3],
}

impl Tobera {
    pub fn de_la_nave(transformacion: Mat4) -> Self {
        Self::en_el_modelo(transformacion, TOBERA_DEL_MODELO)
    }

    pub fn en_el_modelo(transformacion: Mat4, lugar: Vec3) -> Self {
        let eje_x = transformacion.transform_vector3(Vec3::X);
        Self {
            lugar: transformacion.transform_point3(lugar),
            atras: transformacion
                .transform_vector3(Vec3::NEG_Z)
                .normalize_or(Vec3::Z),
            derecha: eje_x.normalize_or(Vec3::X),
            arriba: transformacion
                .transform_vector3(Vec3::Y)
                .normalize_or(Vec3::Y),
            tamanio: eje_x.length(),
            color: COLOR_EXTERIOR,
        }
    }

    pub fn del_motor(transformacion: Mat4, motor: &Motor) -> Self {
        let tobera = Self::en_el_modelo(transformacion, motor.lugar);
        Self {
            tamanio: tobera.tamanio * motor.tamanio,
            color: motor.color,
            ..tobera
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Empuje {
    pub intensidad: f32,
    pub turbo: f32,
    pub fase: f32,
    pub tiempo: f32,
    pub muestras: u32,
}

pub fn plumas_de_la_tobera(tobera: &Tobera, empuje: &Empuje) -> [Pluma; 2] {
    let intensidad = empuje.intensidad.clamp(0.0, 1.0);
    let estiramiento = 1.0 + empuje.turbo.clamp(0.0, 1.0);
    let latido = 1.0 + FUERZA_DEL_LATIDO * (empuje.tiempo * RITMO_DEL_LATIDO * TAU).sin();
    let brillo = BRILLO_MINIMO + (1.0 - BRILLO_MINIMO) * intensidad.max(empuje.turbo);
    let tamanio = tobera.tamanio;
    let base = tobera.lugar - tobera.atras * HUNDIMIENTO * tamanio;
    let largo_exterior =
        (LARGO_EXTERIOR + LARGO_EXTRA_POR_EMPUJE * intensidad) * tamanio * estiramiento * latido;
    let exterior = Pluma::nueva(
        base,
        tobera.atras * largo_exterior,
        RADIO_EXTERIOR * tamanio * latido,
        aditivo(tobera.color, brillo),
    )
    .con_fase(empuje.fase)
    .con_turbulencia(TURBULENCIA_EXTERIOR)
    .con_muestras(empuje.muestras);
    let nucleo = Pluma::nueva(
        base,
        tobera.atras * LARGO_DEL_NUCLEO * tamanio * estiramiento * latido,
        RADIO_DEL_NUCLEO * tamanio,
        aditivo(COLOR_DEL_NUCLEO, brillo),
    )
    .con_fase(empuje.fase * 1.3)
    .con_turbulencia(TURBULENCIA_DEL_NUCLEO)
    .con_muestras(empuje.muestras);
    [exterior, nucleo]
}

pub fn componer_tobera(escena: &mut Escena, tobera: &Tobera, empuje: &Empuje) {
    for pluma in plumas_de_la_tobera(tobera, empuje) {
        escena.agregar_pluma(pluma);
    }
    let fuerza = empuje.intensidad.max(empuje.turbo);
    let halo = de_la_tobera(tobera.lugar, fuerza);
    let [rojo, verde, azul] = tobera.color;
    escena.agregar_resplandor(
        Resplandor {
            radio: halo.radio * (tobera.tamanio / TAMANIO_DE_REFERENCIA).min(1.0),
            color: if tobera.color == COLOR_EXTERIOR {
                halo.color
            } else {
                [rojo, verde, azul, 0.0]
            },
            ..halo
        }
        .atenuado(ATENUACION_DEL_HALO),
    );
}

fn aditivo(color: [f32; 3], brillo: f32) -> [f32; 4] {
    [color[0] * brillo, color[1] * brillo, color[2] * brillo, 0.0]
}
