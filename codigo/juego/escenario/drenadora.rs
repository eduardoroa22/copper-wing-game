use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use super::materiales::{Chapa, HIERRO, LAMINA_DE_MATERIALES, liso};
use crate::motor::{Almacen, DatosModelo, IdModelo, Moldeador, Revestidor, Tinte};

const ACERO: Tinte = Tinte::mate([74, 78, 88]);
const ACERO_OSCURO: Tinte = Tinte::mate([38, 40, 46]);
const NARANJA: Tinte = Tinte::mate([238, 128, 40]);
const BRASA: Tinte = Tinte::luminoso([255, 74, 30]);
const AGUA_OSCURA: Tinte = Tinte::mate([38, 108, 112]);
const AGUA_CLARA: Tinte = Tinte::mate([92, 176, 170]);
const ESPUMA: Tinte = Tinte::mate([232, 244, 240]);
const LADOS: usize = 10;
const PANIOS_DE_LA_OLA: usize = 26;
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
    let perfil = [
        (Vec3::new(0.0, -0.3, -3.4), AGUA_OSCURA),
        (Vec3::new(0.0, 0.45, -1.5), AGUA_OSCURA),
        (Vec3::new(0.0, 0.88, -0.45), AGUA_CLARA),
        (Vec3::new(0.0, 1.0, 0.1), ESPUMA),
        (Vec3::new(0.0, 0.9, 0.42), ESPUMA),
        (Vec3::new(0.0, 0.5, 0.2), AGUA_CLARA),
        (Vec3::new(0.0, -0.3, 0.9), AGUA_OSCURA),
    ];
    let punto = |panio: usize, vertice: usize| {
        let x = (panio as f32 / PANIOS_DE_LA_OLA as f32 * 2.0 - 1.0) * MEDIO_ANCHO_DE_LA_OLA;
        let vaiven = (panio as f32 * 1.9).sin() * 0.06;
        let alto = if vertice == 0 || vertice == perfil.len() - 1 {
            0.0
        } else {
            vaiven
        };
        perfil[vertice].0 + Vec3::new(x, alto, (panio as f32 * 0.8).sin() * 0.5)
    };
    for panio in 0..PANIOS_DE_LA_OLA {
        for vertice in 0..perfil.len() - 1 {
            let cara = [
                punto(panio, vertice),
                punto(panio + 1, vertice),
                punto(panio + 1, vertice + 1),
                punto(panio, vertice + 1),
            ];
            let interior = Vec3::new(cara[0].x, 0.3, -0.6);
            moldeador.poligono(perfil[vertice + 1].1, &cara, interior);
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
        for modelo in [
            pie(),
            rodilla(Tinte::mate([1; 3])),
            tramo_de_manguera(),
            ola(),
        ] {
            assert!(triangulos(&modelo) < 420, "{}", triangulos(&modelo));
        }
        for vertice in &hueso(5.0, 4.0).piezas[0].vertices {
            assert!((-0.01..=1.01).contains(&vertice.posicion[1]));
        }
    }
}
