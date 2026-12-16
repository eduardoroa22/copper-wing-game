use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use super::materiales::{
    Chapa, HIERRO, HUESO, LAMINA_DE_MATERIALES, LATON, ROJO, liso, tabla, veta,
};
use super::paleta::LUZ_TEAL;
use crate::motor::{Almacen, DatosModelo, IdModelo, Moldeador, Revestidor};

const LARGO_DEL_MURO: f32 = 60.0;
const CIMA: f32 = 30.0;
const HONDURA: f32 = -48.0;
const ALTO_DEL_SILLAR: f32 = 13.0;
const MEDIO_ANCHO: f32 = 46.0;
const ALTO_DE_LA_PLANCHA: f32 = 52.0;
const HILERAS_DE_LA_PLANCHA: usize = 5;
const PANIOS_DE_LA_PLANCHA: usize = 8;
const RADIO_DE_LA_RUEDA: f32 = 3.2;
const RAYOS: usize = 6;

#[derive(Clone, Copy)]
pub struct ModelosDeLasEsclusas {
    pub muro: IdModelo,
    pub marco: IdModelo,
    pub plancha: IdModelo,
    pub rueda: IdModelo,
    pub liston: IdModelo,
}

impl ModelosDeLasEsclusas {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        let mut vestir =
            |modelo: DatosModelo| almacen.crear_malla_revestida(&modelo, LAMINA_DE_MATERIALES);
        Self {
            muro: vestir(muro()),
            marco: vestir(marco()),
            plancha: vestir(plancha()),
            rueda: vestir(rueda()),
            liston: almacen.crear_malla(&liston()),
        }
    }
}

fn muro() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let hileras = ((CIMA - HONDURA) / ALTO_DEL_SILLAR).ceil() as usize;
    for hilera in 0..hileras {
        let altura = HONDURA + (hilera as f32 + 0.5) * ALTO_DEL_SILLAR;
        let retranqueo = -(hilera as f32) * 0.5;
        for panio in 0..3 {
            let lejania = (panio as f32 - 1.0) * LARGO_DEL_MURO / 3.0;
            revestidor.caja(
                tabla(hilera * 2 + panio),
                Vec3::new(retranqueo, altura, lejania),
                Vec3::new(4.0, ALTO_DEL_SILLAR - 0.4, LARGO_DEL_MURO / 3.0 - 0.3),
                Quat::IDENTITY,
            );
        }
        revestidor.caja(
            liso(LATON),
            Vec3::new(retranqueo + 2.0, altura + ALTO_DEL_SILLAR * 0.5, 0.0),
            Vec3::new(0.9, 0.7, LARGO_DEL_MURO),
            Quat::IDENTITY,
        );
    }
    for lejania in [-LARGO_DEL_MURO * 0.5 + 3.0, 3.0] {
        let pie = Vec3::new(3.2, HONDURA, lejania);
        let cima = Vec3::new(0.6, CIMA + 5.0, lejania);
        revestidor.tubo(veta(3), pie, cima, 1.5, 7);
        for altura in [-16.0, 4.0, 22.0] {
            let nudo = pie.lerp(cima, (altura - HONDURA) / (CIMA + 5.0 - HONDURA));
            revestidor.tubo(
                liso(HIERRO),
                nudo - Vec3::Y * 0.6,
                nudo + Vec3::Y * 0.6,
                1.85,
                7,
            );
        }
    }
    let pasarela = Vec3::new(-3.0, CIMA + 2.2, 0.0);
    revestidor.caja(
        tabla(5),
        pasarela,
        Vec3::new(7.0, 0.7, LARGO_DEL_MURO),
        Quat::IDENTITY,
    );
    revestidor.terminar()
}

fn marco() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    for lado in [-1.0, 1.0] {
        let centro = Vec3::new(
            lado * (MEDIO_ANCHO - 2.5),
            (CIMA + HONDURA) * 0.5 + 6.0,
            0.0,
        );
        let tamanio = Vec3::new(6.0, CIMA - HONDURA + 12.0, 8.0);
        revestidor.caja(Chapa::Cobre.fila(1), centro, tamanio, Quat::IDENTITY);
        let polea = Vec3::new(lado * (MEDIO_ANCHO - 2.5), CIMA + 14.0, 0.0);
        revestidor.tubo(
            liso(LATON),
            polea - Vec3::X * 2.0,
            polea + Vec3::X * 2.0,
            4.0,
            12,
        );
    }
    let viga = Vec3::new(0.0, CIMA + 12.0, 0.0);
    let largo = Vec3::new(MEDIO_ANCHO * 2.0 + 4.0, 5.0, 6.0);
    revestidor.caja(tabla(0), viga, largo, Quat::IDENTITY);
    revestidor.caja(
        liso(ROJO),
        viga + Vec3::Y * 3.0,
        Vec3::new(MEDIO_ANCHO * 2.0 + 8.0, 1.0, 9.0),
        Quat::IDENTITY,
    );
    revestidor.terminar()
}

fn plancha() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let alto = ALTO_DE_LA_PLANCHA / HILERAS_DE_LA_PLANCHA as f32;
    let ancho = (MEDIO_ANCHO - 4.0) * 2.0 / PANIOS_DE_LA_PLANCHA as f32;
    for hilera in 0..HILERAS_DE_LA_PLANCHA {
        for panio in 0..PANIOS_DE_LA_PLANCHA {
            let centro = Vec3::new(
                (panio as f32 + 0.5 - PANIOS_DE_LA_PLANCHA as f32 * 0.5) * ancho,
                -(hilera as f32 + 0.5) * alto - 1.2,
                0.0,
            );
            let retal = if (hilera + panio).is_multiple_of(3) {
                tabla(hilera + panio)
            } else {
                Chapa::Cobre.placa(hilera * 3 + panio)
            };
            let tamanio = Vec3::new(ancho - 0.25, alto - 0.25, 2.2);
            revestidor.caja(retal, centro, tamanio, Quat::IDENTITY);
        }
    }
    revestidor.caja(
        liso(HUESO),
        Vec3::new(0.0, -0.7, 0.0),
        Vec3::new((MEDIO_ANCHO - 4.0) * 2.0, 1.4, 4.0),
        Quat::IDENTITY,
    );
    revestidor.terminar()
}

fn rueda() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let lados = RAYOS * 2;
    let punto = |lado: usize| {
        let (seno, coseno) = (lado as f32 / lados as f32 * TAU).sin_cos();
        Vec3::new(coseno, seno, 0.0) * RADIO_DE_LA_RUEDA
    };
    for lado in 0..lados {
        revestidor.tubo(liso(LATON), punto(lado), punto(lado + 1), 0.45, 6);
        if lado.is_multiple_of(2) {
            revestidor.tubo(liso(HUESO), Vec3::ZERO, punto(lado), 0.28, 5);
        }
    }
    revestidor.tubo(liso(ROJO), Vec3::NEG_Z * 1.6, Vec3::Z * 0.6, 0.9, 8);
    revestidor.caja(
        liso(ROJO),
        Vec3::Z * 0.6,
        Vec3::new(1.2, 1.2, 0.2),
        Quat::IDENTITY,
    );
    revestidor.terminar()
}

fn liston() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    moldeador.caja(
        LUZ_TEAL,
        Vec3::ZERO,
        Vec3::new((MEDIO_ANCHO - 4.0) * 2.0, 0.5, 0.5),
        Quat::IDENTITY,
    );
    moldeador.terminar()
}

#[cfg(test)]
mod pruebas {
    use super::{marco, muro, plancha, rueda};
    use crate::motor::DatosModelo;

    fn triangulos(modelo: &DatosModelo) -> usize {
        modelo.piezas.iter().map(|una| una.indices.len() / 3).sum()
    }

    #[test]
    fn las_piezas_de_la_esclusa_son_ligeras_y_la_plancha_cuelga_del_borde() {
        assert!(triangulos(&muro()) < 420);
        assert!(triangulos(&marco()) < 120);
        assert!(triangulos(&plancha()) < 520);
        assert!(triangulos(&rueda()) < 260);
        for vertice in &plancha().piezas[0].vertices {
            assert!(vertice.posicion[1] <= 0.01);
        }
    }
}
