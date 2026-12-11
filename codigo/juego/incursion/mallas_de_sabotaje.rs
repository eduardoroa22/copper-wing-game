use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};

use super::engranaje::{GROSOR_DEL_ENGRANAJE, HUECO_VISUAL, RADIO_DEL_EJE, RADIO_DEL_ENGRANAJE};
use super::paleta_del_interior::{
    ACERO, ACERO_CLARO, ACERO_MEDIO, CARCASA, COSTILLA, FILO, JUNTA, PUNTA, cilindro,
    franjas_de_peligro,
};
use crate::motor::{DatosModelo, Moldeador, Tinte};

const ANILLOS_DE_PUAS: usize = 18;
const PUAS_POR_ANILLO: usize = 6;
const RADIO_DEL_NUCLEO: f32 = 2.3;
const ALCANCE_DE_LAS_PUAS: f32 = 4.2;
const SEGMENTOS_DEL_ENGRANAJE: usize = 26;
const RADIO_INTERIOR: f32 = 5.2;
const RADIO_DE_LOS_RAYOS: f32 = 9.0;
const RADIO_DE_LA_LLANTA: f32 = 21.0;
const PASO_DE_LOS_DIENTES: f32 = 12.0 * std::f32::consts::PI / 180.0;

pub fn hoja_de_compuerta() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    moldeador.caja(
        ACERO_MEDIO,
        Vec3::new(0.5, 0.0, 0.0),
        Vec3::ONE,
        Quat::IDENTITY,
    );
    for alto in [-0.3, 0.0, 0.3] {
        moldeador.caja(
            COSTILLA,
            Vec3::new(0.5, alto, 0.56),
            Vec3::new(1.0, 0.025, 0.14),
            Quat::IDENTITY,
        );
    }
    for largo in [0.25, 0.55] {
        moldeador.caja(
            COSTILLA,
            Vec3::new(largo, 0.0, 0.55),
            Vec3::new(0.02, 1.0, 0.12),
            Quat::IDENTITY,
        );
    }
    franjas_de_peligro(
        &mut moldeador,
        Vec3::new(0.82, -0.48, 0.63),
        Vec3::X * 0.15,
        Vec3::Y * 0.96,
        14,
    );
    moldeador.caja(
        FILO,
        Vec3::new(0.99, 0.0, 0.0),
        Vec3::new(0.03, 1.0, 1.3),
        Quat::IDENTITY,
    );
    moldeador.terminar()
}

pub fn rodillo_de_puas() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    cilindro(
        &mut moldeador,
        ACERO_MEDIO,
        RADIO_DEL_NUCLEO,
        -40.0,
        40.0,
        Quat::IDENTITY,
        Vec3::ZERO,
    );
    for anillo in 0..ANILLOS_DE_PUAS {
        let x = -34.0 + anillo as f32 * 68.0 / (ANILLOS_DE_PUAS - 1) as f32;
        for pua in 0..PUAS_POR_ANILLO {
            let angulo = (pua as f32 + 0.5 * (anillo % 2) as f32) / PUAS_POR_ANILLO as f32 * TAU;
            pua_en(&mut moldeador, x, angulo);
        }
    }
    for x in [-24.5, 24.5] {
        cilindro(
            &mut moldeador,
            COSTILLA,
            3.1,
            x - 1.2,
            x + 1.2,
            Quat::IDENTITY,
            Vec3::ZERO,
        );
    }
    moldeador.terminar()
}

pub fn engranaje_gigante() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let inicio = HUECO_VISUAL * 0.5;
    let tramo = (TAU - HUECO_VISUAL) / SEGMENTOS_DEL_ENGRANAJE as f32;
    let medio = GROSOR_DEL_ENGRANAJE * 0.5;
    for segmento in 0..SEGMENTOS_DEL_ENGRANAJE {
        let desde = inicio + tramo * segmento as f32;
        let hasta = desde + tramo;
        let rayo = segmento % 3 == 1;
        sector(
            &mut moldeador,
            ACERO_CLARO,
            [RADIO_INTERIOR, RADIO_DE_LOS_RAYOS],
            [desde, hasta],
            medio,
        );
        let (tinte, grosor) = if rayo {
            (ACERO_MEDIO, medio)
        } else {
            (ACERO, medio * 0.55)
        };
        sector(
            &mut moldeador,
            tinte,
            [RADIO_DE_LOS_RAYOS, RADIO_DE_LA_LLANTA],
            [desde, hasta],
            grosor,
        );
        sector(
            &mut moldeador,
            ACERO_CLARO,
            [RADIO_DE_LA_LLANTA, RADIO_DEL_ENGRANAJE],
            [desde, hasta],
            medio,
        );
    }
    let mut angulo = inicio + PASO_DE_LOS_DIENTES * 0.5;
    while angulo < TAU - inicio {
        let lugar = Vec3::new(angulo.cos(), angulo.sin(), 0.0) * (RADIO_DEL_ENGRANAJE + 1.6);
        let giro = Quat::from_rotation_z(angulo);
        moldeador.caja(
            ACERO_MEDIO,
            lugar,
            Vec3::new(3.4, 2.9, GROSOR_DEL_ENGRANAJE * 0.9),
            giro,
        );
        angulo += PASO_DE_LOS_DIENTES;
    }
    for lado in [-1.0, 1.0] {
        let borde = inicio * lado;
        let medio_del_filo = (RADIO_INTERIOR + RADIO_DEL_ENGRANAJE) * 0.5;
        let lugar = Vec3::new(borde.cos(), borde.sin(), 0.0) * medio_del_filo;
        let tamanio = Vec3::new(
            RADIO_DEL_ENGRANAJE - RADIO_INTERIOR,
            0.7,
            GROSOR_DEL_ENGRANAJE * 1.1,
        );
        moldeador.caja(FILO, lugar, tamanio, Quat::from_rotation_z(borde));
    }
    franjas_de_peligro(
        &mut moldeador,
        Vec3::new(-RADIO_DE_LA_LLANTA - 1.5, -6.0, medio + 0.02),
        Vec3::X * 3.0,
        Vec3::Y * 12.0,
        5,
    );
    moldeador.terminar()
}

pub fn eje_del_engranaje() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let largo = Quat::from_rotation_y(-FRAC_PI_2);
    cilindro(
        &mut moldeador,
        FILO,
        RADIO_DEL_EJE,
        -2.6,
        2.6,
        largo,
        Vec3::ZERO,
    );
    for giro in [0.0, FRAC_PI_2] {
        moldeador.caja(
            JUNTA,
            Vec3::Z * 2.7,
            Vec3::new(RADIO_DEL_EJE * 1.6, 0.8, 0.4),
            Quat::from_rotation_z(giro),
        );
    }
    cilindro(
        &mut moldeador,
        CARCASA,
        RADIO_DEL_EJE * 0.45,
        2.6,
        3.3,
        largo,
        Vec3::ZERO,
    );
    moldeador.terminar()
}

fn pua_en(moldeador: &mut Moldeador, x: f32, angulo: f32) {
    let radial = Vec3::new(0.0, angulo.cos(), angulo.sin());
    let lateral = Vec3::new(0.0, -angulo.sin(), angulo.cos());
    let base = |radio: f32, ancho: f32| -> [Vec3; 4] {
        let centro = Vec3::X * x + radial * radio;
        [
            centro + Vec3::X * ancho + lateral * ancho,
            centro - Vec3::X * ancho + lateral * ancho,
            centro - Vec3::X * ancho - lateral * ancho,
            centro + Vec3::X * ancho - lateral * ancho,
        ]
    };
    let punta = Vec3::X * x + radial * (ALCANCE_DE_LAS_PUAS - 0.6);
    let centro = Vec3::X * x;
    piramide(
        moldeador,
        ACERO,
        base(RADIO_DEL_NUCLEO - 0.2, 0.7),
        punta,
        centro,
    );
    let cuello = Vec3::X * x + radial * (ALCANCE_DE_LAS_PUAS + 0.15);
    piramide(
        moldeador,
        PUNTA,
        base(ALCANCE_DE_LAS_PUAS - 0.95, 0.32),
        cuello,
        centro,
    );
}

fn piramide(moldeador: &mut Moldeador, tinte: Tinte, base: [Vec3; 4], punta: Vec3, interior: Vec3) {
    for lado in 0..4 {
        let cara = [base[lado], base[(lado + 1) % 4], punta];
        moldeador.triangulo(tinte, cara, interior);
    }
}

fn sector(
    moldeador: &mut Moldeador,
    tinte: Tinte,
    radios: [f32; 2],
    angulos: [f32; 2],
    medio: f32,
) {
    let punto =
        |radio: f32, angulo: f32, z: f32| Vec3::new(angulo.cos() * radio, angulo.sin() * radio, z);
    let cara = |z: f32| {
        [
            punto(radios[0], angulos[0], z),
            punto(radios[1], angulos[0], z),
            punto(radios[1], angulos[1], z),
            punto(radios[0], angulos[1], z),
        ]
    };
    moldeador.prisma(tinte, &cara(-medio), &cara(medio));
}
