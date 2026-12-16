use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use super::materiales::{Chapa, HIERRO, LAMINA_DE_MATERIALES, liso};
use crate::motor::{Almacen, DatosModelo, IdModelo, Moldeador, Revestidor, Tinte};
use crate::utilidades::Azar;

const ACERO: Tinte = Tinte::mate([74, 78, 88]);
const ACERO_OSCURO: Tinte = Tinte::mate([38, 40, 46]);
const NARANJA: Tinte = Tinte::mate([238, 128, 40]);
const BRASA: Tinte = Tinte::luminoso([255, 74, 30]);
const AGUAS: [Tinte; 5] = [
    Tinte::mate([44, 112, 116]),
    Tinte::mate([50, 121, 124]),
    Tinte::mate([57, 130, 132]),
    Tinte::mate([65, 140, 140]),
    Tinte::mate([142, 200, 194]),
];
const ESPUMA: Tinte = Tinte::mate([198, 222, 218]);
const LADOS: usize = 10;
const PANIOS_DE_LA_OLA: usize = 84;
const SEMILLA_DE_LA_OLA: u32 = 313;
const MEDIO_ANCHO_DE_LA_OLA: f32 = 190.0;

#[derive(Clone, Copy)]
pub struct ModelosDeLaDrenadora {
    pub muslo: IdModelo,
    pub canilla: IdModelo,
    pub pie: IdModelo,
    pub rodilla: IdModelo,
    pub rodilla_rota: IdModelo,
    pub tramo: IdModelo,
    pub ola: IdModelo,
}

impl ModelosDeLaDrenadora {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        Self {
            muslo: almacen.crear_malla_revestida(&hueso(5.6, 4.4), LAMINA_DE_MATERIALES),
            canilla: almacen.crear_malla_revestida(&hueso(4.0, 3.0), LAMINA_DE_MATERIALES),
            pie: almacen.crear_malla(&pie()),
            rodilla: almacen.crear_malla(&rodilla(BRASA)),
            rodilla_rota: almacen.crear_malla(&rodilla(ACERO_OSCURO)),
            tramo: almacen.crear_malla(&tramo_de_manguera()),
            ola: almacen.crear_malla(&ola()),
        }
    }
}

fn hueso(ancho: f32, fondo: f32) -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    for (indice, (desde, hasta, gordura)) in
        [(0.0, 0.34, 1.0), (0.34, 0.68, 0.86), (0.68, 1.0, 0.74)]
            .into_iter()
            .enumerate()
    {
        revestidor.caja(
            Chapa::Acero.placa(indice * 2),
            Vec3::Y * (desde + hasta) * 0.5,
            Vec3::new(ancho * gordura, (hasta - desde) * 0.97, fondo * gordura),
            Quat::IDENTITY,
        );
    }
    for lado in [-1.0, 1.0] {
        let piston = Vec3::new(lado * ancho * 0.62, 0.0, 0.0);
        revestidor.tubo(
            liso(HIERRO),
            piston + Vec3::Y * 0.08,
            piston + Vec3::Y * 0.8,
            0.7,
            6,
        );
    }
    revestidor.terminar()
}

fn disco(radio: f32, altura: f32) -> Vec<Vec3> {
    (0..LADOS)
        .map(|lado| {
            let (seno, coseno) = (lado as f32 / LADOS as f32 * TAU).sin_cos();
            Vec3::new(coseno * radio, altura, seno * radio)
        })
        .collect()
}

fn pie() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    moldeador.prisma(ACERO_OSCURO, &disco(8.4, -1.5), &disco(7.6, 1.4));
    moldeador.prisma(NARANJA, &disco(7.8, 1.4), &disco(7.4, 2.3));
    moldeador.prisma(ACERO, &disco(6.2, 2.3), &disco(3.2, 6.4));
    moldeador.terminar()
}

fn rodilla(luz: Tinte) -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let acostado = Quat::from_rotation_x(TAU * 0.25);
    let girar = |puntos: Vec<Vec3>| -> Vec<Vec3> {
        puntos.into_iter().map(|punto| acostado * punto).collect()
    };
    moldeador.prisma(
        ACERO_OSCURO,
        &girar(disco(5.2, -3.4)),
        &girar(disco(5.2, 3.4)),
    );
    for cara in [-1.0, 1.0] {
        moldeador.prisma(
            NARANJA,
            &girar(disco(4.4, cara * 3.4)),
            &girar(disco(4.0, cara * 4.0)),
        );
        moldeador.prisma(
            luz,
            &girar(disco(2.9, cara * 4.0)),
            &girar(disco(2.4, cara * 4.7)),
        );
    }
    moldeador.terminar()
}

fn tramo_de_manguera() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    for anillo in 0..3 {
        let desde = anillo as f32 / 3.0;
        let medio = desde + 1.0 / 6.0;
        let hasta = desde + 1.0 / 3.0;
        let tinte = if anillo == 1 { ACERO } else { ACERO_OSCURO };
        moldeador.prisma(tinte, &disco(2.3, desde), &disco(2.9, medio));
        moldeador.prisma(tinte, &disco(2.9, medio), &disco(2.3, hasta));
    }
    moldeador.terminar()
}

fn ola() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let mut azar = Azar::nuevo(SEMILLA_DE_LA_OLA);
    let perfil = [
        Vec3::new(0.0, -0.3, -3.4),
        Vec3::new(0.0, 0.3, -2.0),
        Vec3::new(0.0, 0.66, -1.1),
        Vec3::new(0.0, 0.9, -0.4),
        Vec3::new(0.0, 1.0, 0.12),
        Vec3::new(0.0, 0.9, 0.4),
        Vec3::new(0.0, 0.68, 0.3),
        Vec3::new(0.0, 0.36, 0.24),
        Vec3::new(0.0, -0.3, 0.7),
    ];
    let onda = |panio: usize, fila: usize| {
        let paso = panio as f32;
        let alto = (paso * 0.9 + fila as f32).sin() * 0.018 + (paso * 2.3).sin() * 0.014;
        let hondo = (paso * 0.55).sin() * 0.16 + (paso * 1.7 + fila as f32 * 0.8).sin() * 0.06;
        Vec3::new(0.0, alto, hondo)
    };
    let punto = |panio: usize, fila: usize| {
        let x = (panio as f32 / PANIOS_DE_LA_OLA as f32 * 2.0 - 1.0) * MEDIO_ANCHO_DE_LA_OLA;
        let borde = fila == 0 || fila == perfil.len() - 1;
        let vaiven = if borde { Vec3::ZERO } else { onda(panio, fila) };
        perfil[fila] + vaiven + Vec3::X * x
    };
    for panio in 0..PANIOS_DE_LA_OLA {
        for fila in 0..perfil.len() - 1 {
            let tinte = match fila {
                3 | 4 => ESPUMA,
                2 | 5 => AGUAS[4],
                _ => {
                    let hondura = fila.min(perfil.len() - 2 - fila);
                    AGUAS[(hondura + azar.indice(2)).min(3)]
                }
            };
            let cara = [
                punto(panio, fila),
                punto(panio + 1, fila),
                punto(panio + 1, fila + 1),
                punto(panio, fila + 1),
            ];
            let interior = Vec3::new(cara[0].x, 0.3, -0.6);
            moldeador.poligono(tinte, &cara, interior);
        }
    }
    moldeador.terminar()
}

#[cfg(test)]
mod pruebas {
    use super::{hueso, ola, pie, rodilla, tramo_de_manguera};
    use crate::motor::{DatosModelo, Tinte};

    fn triangulos(modelo: &DatosModelo) -> usize {
        modelo.piezas.iter().map(|una| una.indices.len() / 3).sum()
    }

    #[test]
    fn las_piezas_del_jefe_son_ligeras_y_los_huesos_miden_uno() {
        for modelo in [pie(), rodilla(Tinte::mate([1; 3])), tramo_de_manguera()] {
            assert!(triangulos(&modelo) < 420, "{}", triangulos(&modelo));
        }
        assert!(triangulos(&ola()) < 1_500);
        for vertice in &hueso(5.0, 4.0).piezas[0].vertices {
            assert!((-0.01..=1.01).contains(&vertice.posicion[1]));
        }
    }
}
