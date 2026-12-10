use std::f32::consts::FRAC_PI_2;

use glam::{Vec2, Vec3};

use super::silo::{Papel, Silo};
use crate::utilidades::Azar;

pub const DISPERSION_EN_PROFUNDIDAD: f32 = 10.0;
const TRAMOS_POR_PUERTA: u32 = 4;
const TRAMO_CON_OBSTACULO: u32 = 2;
const PROBABILIDAD_DE_OBSTACULO_EXTRA: f32 = 0.3;
const TRAMOS_POR_DECORADO: u32 = 3;
const PASILLO_DE_OBSTACULOS: Vec2 = Vec2::new(25.0, 14.0);
const TAMANIO_DE_OBSTACULO: (f32, f32) = (6.0, 10.0);
const INCLINACION_DE_OBSTACULO: f32 = 0.6;
const BORDE_DE_PUERTA: (f32, f32) = (44.0, 50.0);
const BORDE_ABIERTO: (f32, f32) = (52.0, 74.0);
const ALTURA_DE_MURALLA: (f32, f32) = (-24.0, 20.0);
const ANCHO_DEL_GRUPO: f32 = 12.0;
const ALTO_DEL_GRUPO: f32 = 12.0;
const SILOS_POR_GRUPO: usize = 3;
const TAMANIO_DE_MURALLA: (f32, f32) = (9.0, 16.0);
const INCLINACION_DEL_GRUPO: f32 = 0.35;
const DINTEL: (f32, f32) = (31.0, 36.0);
const TAMANIO_DEL_DINTEL: (f32, f32) = (14.0, 18.0);
const LATERAL_DEL_DECORADO: (f32, f32) = (170.0, 260.0);
const ALTURA_DEL_DECORADO: (f32, f32) = (-80.0, 70.0);
const TAMANIO_DEL_DECORADO: (f32, f32) = (28.0, 44.0);
const FONDO_EXTRA_DEL_DECORADO: f32 = 60.0;

pub fn trazar_tramo(azar: &mut Azar, numero: u32, profundidad: f32) -> Vec<Silo> {
    let mut silos = Vec::new();
    let es_puerta = numero.is_multiple_of(TRAMOS_POR_PUERTA);
    let paso = numero % TRAMOS_POR_PUERTA;
    let hay_obstaculo = paso == TRAMO_CON_OBSTACULO
        || (!es_puerta && azar.fraccion() < PROBABILIDAD_DE_OBSTACULO_EXTRA);
    if hay_obstaculo {
        silos.push(obstaculo(azar, profundidad));
    }
    let lado = if numero.is_multiple_of(2) { 1.0 } else { -1.0 };
    if es_puerta {
        grupo(azar, &mut silos, lado, profundidad, BORDE_DE_PUERTA);
        grupo(azar, &mut silos, -lado, profundidad, BORDE_DE_PUERTA);
        silos.push(dintel(azar, profundidad));
    } else {
        grupo(azar, &mut silos, lado, profundidad, BORDE_ABIERTO);
    }
    if numero.is_multiple_of(TRAMOS_POR_DECORADO) {
        silos.push(decorado(azar, profundidad));
    }
    silos
}

fn entre(azar: &mut Azar, limites: (f32, f32)) -> f32 {
    azar.entre(limites.0, limites.1)
}

fn desvio_de_profundidad(azar: &mut Azar) -> f32 {
    azar.entre(-DISPERSION_EN_PROFUNDIDAD, DISPERSION_EN_PROFUNDIDAD)
}

fn obstaculo(azar: &mut Azar, profundidad: f32) -> Silo {
    let lugar = Vec3::new(
        azar.entre(-PASILLO_DE_OBSTACULOS.x, PASILLO_DE_OBSTACULOS.x),
        azar.entre(-PASILLO_DE_OBSTACULOS.y, PASILLO_DE_OBSTACULOS.y),
        profundidad + desvio_de_profundidad(azar),
    );
    let tamanio = entre(azar, TAMANIO_DE_OBSTACULO);
    let inclinacion = azar.entre(-INCLINACION_DE_OBSTACULO, INCLINACION_DE_OBSTACULO);
    Silo::nuevo(azar, Papel::Obstaculo, lugar, tamanio, inclinacion)
}

fn grupo(azar: &mut Azar, silos: &mut Vec<Silo>, lado: f32, profundidad: f32, borde: (f32, f32)) {
    let lateral = entre(azar, borde);
    let altura = entre(azar, ALTURA_DE_MURALLA);
    let inclinacion = azar.entre(-INCLINACION_DEL_GRUPO, INCLINACION_DEL_GRUPO);
    let cantidad = 1 + azar.indice(SILOS_POR_GRUPO);
    for miembro in 0..cantidad {
        let hacia_afuera = if miembro == 0 {
            0.0
        } else {
            azar.entre(ANCHO_DEL_GRUPO * 0.4, ANCHO_DEL_GRUPO)
        };
        let lugar = Vec3::new(
            lado * (lateral + hacia_afuera),
            altura + azar.entre(-ALTO_DEL_GRUPO, ALTO_DEL_GRUPO) * 0.5,
            profundidad + desvio_de_profundidad(azar),
        );
        let tamanio = entre(azar, TAMANIO_DE_MURALLA);
        let propia = inclinacion + azar.entre(-0.12, 0.12);
        silos.push(Silo::nuevo(azar, Papel::Muralla, lugar, tamanio, propia));
    }
}

fn dintel(azar: &mut Azar, profundidad: f32) -> Silo {
    let lugar = Vec3::new(
        azar.entre(-12.0, 12.0),
        entre(azar, DINTEL),
        profundidad + desvio_de_profundidad(azar),
    );
    let tamanio = entre(azar, TAMANIO_DEL_DINTEL);
    let inclinacion = FRAC_PI_2 + azar.entre(-0.15, 0.15);
    Silo::nuevo(azar, Papel::Muralla, lugar, tamanio, inclinacion)
}

fn decorado(azar: &mut Azar, profundidad: f32) -> Silo {
    let lado = if azar.fraccion() < 0.5 { -1.0 } else { 1.0 };
    let lugar = Vec3::new(
        lado * entre(azar, LATERAL_DEL_DECORADO),
        entre(azar, ALTURA_DEL_DECORADO),
        profundidad - FONDO_EXTRA_DEL_DECORADO,
    );
    let tamanio = entre(azar, TAMANIO_DEL_DECORADO);
    let inclinacion = azar.entre(-0.5, 0.5);
    Silo::nuevo(azar, Papel::Decorado, lugar, tamanio, inclinacion)
}
