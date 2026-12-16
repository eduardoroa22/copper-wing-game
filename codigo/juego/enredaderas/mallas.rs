use std::f32::consts::TAU;

use glam::Vec3;

use crate::motor::{DatosModelo, Moldeador, Tinte};

const TALLO_CLARO: Tinte = Tinte::mate([62, 128, 58]);
const TALLO_OSCURO: Tinte = Tinte::mate([38, 88, 42]);
const NUDO: Tinte = Tinte::mate([104, 96, 46]);
const NUDO_OSCURO: Tinte = Tinte::mate([72, 66, 34]);
const HOJA_HAZ: Tinte = Tinte::mate([92, 182, 72]);
const HOJA_HAZ_OSCURA: Tinte = Tinte::mate([70, 150, 58]);
const HOJA_ENVES: Tinte = Tinte::mate([58, 116, 50]);
const NERVIO: Tinte = Tinte::mate([170, 216, 120]);
const LADOS_DEL_TALLO: usize = 6;
const RADIO_DEL_TALLO: f32 = 0.5;
const RADIO_DEL_NUDO: f32 = 0.64;
const ALTO_DEL_NUDO: f32 = 0.22;
const CONTORNO_DE_LA_HOJA: [(f32, f32); 5] = [
    (0.0, 0.0),
    (0.2, 0.22),
    (0.26, 0.48),
    (0.17, 0.74),
    (0.0, 1.0),
];
const PLIEGUE_DE_LA_HOJA: f32 = 0.07;

fn anillo(radio: f32, z: f32, lados: usize) -> Vec<Vec3> {
    (0..lados)
        .map(|lado| {
            let angulo = lado as f32 / lados as f32 * TAU;
            Vec3::new(angulo.cos() * radio, angulo.sin() * radio, z)
        })
        .collect()
}

fn prisma_a_dos_tintes(
    moldeador: &mut Moldeador,
    tintes: [Tinte; 2],
    radio: f32,
    desde: f32,
    hasta: f32,
) {
    let abajo = anillo(radio, desde, LADOS_DEL_TALLO);
    let arriba = anillo(radio, hasta, LADOS_DEL_TALLO);
    let interior = Vec3::Z * (desde + hasta) * 0.5;
    for lado in 0..LADOS_DEL_TALLO {
        let siguiente = (lado + 1) % LADOS_DEL_TALLO;
        let cara = [
            abajo[lado],
            abajo[siguiente],
            arriba[siguiente],
            arriba[lado],
        ];
        moldeador.poligono(tintes[lado % 2], &cara, interior);
    }
    moldeador.poligono(tintes[1], &abajo, interior);
    moldeador.poligono(tintes[1], &arriba, interior);
}

pub fn tallo() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    prisma_a_dos_tintes(
        &mut moldeador,
        [TALLO_CLARO, TALLO_OSCURO],
        RADIO_DEL_TALLO,
        -0.5,
        0.5,
    );
    moldeador.terminar()
}

pub fn nudo() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let medio = ALTO_DEL_NUDO * 0.5;
    prisma_a_dos_tintes(
        &mut moldeador,
        [NUDO, NUDO_OSCURO],
        RADIO_DEL_NUDO,
        -medio,
        medio,
    );
    moldeador.terminar()
}

pub fn hoja() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let nervio: Vec<Vec3> = CONTORNO_DE_LA_HOJA
        .iter()
        .map(|(_, largo)| {
            Vec3::new(
                0.0,
                PLIEGUE_DE_LA_HOJA * (largo * std::f32::consts::PI).sin(),
                *largo,
            )
        })
        .collect();
    for lado in [-1.0, 1.0] {
        let borde: Vec<Vec3> = CONTORNO_DE_LA_HOJA
            .iter()
            .map(|(ancho, largo)| Vec3::new(ancho * lado, 0.0, *largo))
            .collect();
        for tramo in 0..borde.len() - 1 {
            let haz = if tramo % 2 == 0 {
                HOJA_HAZ
            } else {
                HOJA_HAZ_OSCURA
            };
            let caras = [
                [nervio[tramo], borde[tramo], borde[tramo + 1]],
                [nervio[tramo], borde[tramo + 1], nervio[tramo + 1]],
            ];
            for cara in caras {
                moldeador.triangulo(haz, cara, cara[0] - Vec3::Y);
                moldeador.triangulo(HOJA_ENVES, cara, cara[0] + Vec3::Y);
            }
        }
    }
    for tramo in 0..nervio.len() - 1 {
        let alzado = Vec3::Y * 0.012;
        let ancho = Vec3::X * 0.018;
        let cara = [
            nervio[tramo] + alzado - ancho,
            nervio[tramo] + alzado + ancho,
            nervio[tramo + 1] + alzado + ancho,
            nervio[tramo + 1] + alzado - ancho,
        ];
        moldeador.poligono(NERVIO, &cara, nervio[tramo] - Vec3::Y);
    }
    moldeador.terminar()
}
