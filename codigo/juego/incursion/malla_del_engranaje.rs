use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Quat, Vec2, Vec3};

use super::engranaje::{GROSOR_DEL_ENGRANAJE, HUECO_VISUAL, RADIO_DEL_ENGRANAJE};
use super::paleta_del_interior::{
    ACERO, ACERO_CLARO, ACERO_MEDIO, CARCASA, FILO, JUNTA, LAMPARA, cilindro, franjas_de_peligro,
};
use crate::motor::{DatosModelo, Moldeador, Tinte};

pub const ANGULOS_DE_LAS_LAMPARAS: [f32; 3] = [PI * 0.62, PI, PI * 1.38];
pub const RADIO_DE_LAS_LAMPARAS: f32 = 17.5;
pub const ALTURA_DE_LAS_LAMPARAS: f32 = GROSOR_DEL_ENGRANAJE * 0.5 + 0.9;
const OXIDO: Tinte = Tinte::mate([128, 66, 36]);
const OXIDO_OSCURO: Tinte = Tinte::mate([86, 46, 30]);
const ACERO_GASTADO: Tinte = Tinte::mate([196, 190, 180]);
const SEGMENTOS: usize = 26;
const RADIO_INTERIOR: f32 = 5.2;
const RADIO_DE_LOS_PERNOS: f32 = 7.2;
const RADIO_DE_LOS_RAYOS: f32 = 9.0;
const RADIO_DE_LA_LLANTA: f32 = 21.0;
const PASO_DE_LOS_DIENTES: f32 = 12.0 * PI / 180.0;
const PERNOS: usize = 12;
const PERFIL_DEL_DIENTE: [(f32, f32); 6] = [
    (-1.9, -0.3),
    (1.9, -0.3),
    (1.5, 2.0),
    (0.85, 3.2),
    (-0.85, 3.2),
    (-1.5, 2.0),
];

pub fn engranaje_gigante() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let inicio = HUECO_VISUAL * 0.5;
    let tramo = (TAU - HUECO_VISUAL) / SEGMENTOS as f32;
    let medio = GROSOR_DEL_ENGRANAJE * 0.5;
    for segmento in 0..SEGMENTOS {
        let angulos = [
            inicio + tramo * segmento as f32,
            inicio + tramo * (segmento + 1) as f32,
        ];
        poner_segmento(&mut moldeador, segmento, angulos, medio);
    }
    let mut angulo = inicio + PASO_DE_LOS_DIENTES * 0.5;
    let mut numero = 0;
    while angulo < TAU - inicio {
        poner_diente(&mut moldeador, angulo, numero, medio);
        angulo += PASO_DE_LOS_DIENTES;
        numero += 1;
    }
    for perno in 0..PERNOS {
        let angulo = inicio + (TAU - HUECO_VISUAL) * (perno as f32 + 0.5) / PERNOS as f32;
        let lugar = (Vec2::from_angle(angulo) * RADIO_DE_LOS_PERNOS).extend(0.0);
        for lado in [-1.0, 1.0] {
            let (desde, hasta) = (medio * lado, (medio + 0.4) * lado);
            let giro = Quat::from_rotation_y(-FRAC_PI_2);
            cilindro(
                &mut moldeador,
                JUNTA,
                0.55,
                desde.min(hasta),
                desde.max(hasta),
                giro,
                lugar,
            );
        }
    }
    for angulo in ANGULOS_DE_LAS_LAMPARAS {
        poner_lampara(&mut moldeador, angulo, medio);
    }
    poner_filos(&mut moldeador, inicio, medio);
    franjas_de_peligro(
        &mut moldeador,
        Vec3::new(-RADIO_DE_LA_LLANTA - 1.5, -6.0, medio + 0.02),
        Vec3::X * 3.0,
        Vec3::Y * 12.0,
        5,
    );
    moldeador.terminar()
}

fn poner_segmento(moldeador: &mut Moldeador, segmento: usize, angulos: [f32; 2], medio: f32) {
    let rayo = segmento % 3 == 1;
    sector(
        moldeador,
        ACERO_CLARO,
        [RADIO_INTERIOR, RADIO_DE_LOS_RAYOS],
        angulos,
        medio,
    );
    let (tinte, grosor) = if rayo {
        (ACERO_MEDIO, medio)
    } else {
        (ACERO, medio * 0.55)
    };
    sector(
        moldeador,
        tinte,
        [RADIO_DE_LOS_RAYOS, RADIO_DE_LA_LLANTA],
        angulos,
        grosor,
    );
    if segmento % 5 == 2 {
        let parche = [RADIO_DE_LOS_RAYOS + 3.0, RADIO_DE_LA_LLANTA - 2.5];
        sector(moldeador, OXIDO_OSCURO, parche, angulos, grosor + 0.08);
    }
    let llanta = if segmento.is_multiple_of(4) {
        OXIDO
    } else {
        ACERO_CLARO
    };
    sector(
        moldeador,
        llanta,
        [RADIO_DE_LA_LLANTA, RADIO_DEL_ENGRANAJE],
        angulos,
        medio,
    );
}

fn poner_diente(moldeador: &mut Moldeador, angulo: f32, numero: usize, medio: f32) {
    let radial = Vec2::from_angle(angulo);
    let tangente = radial.perp();
    let punto = |(lado, alto): (f32, f32), z: f32| {
        (radial * (RADIO_DEL_ENGRANAJE + alto) + tangente * lado).extend(z)
    };
    let grueso = medio * 0.9;
    let frente: Vec<Vec3> = PERFIL_DEL_DIENTE
        .iter()
        .map(|par| punto(*par, grueso))
        .collect();
    let fondo: Vec<Vec3> = PERFIL_DEL_DIENTE
        .iter()
        .map(|par| punto(*par, -grueso))
        .collect();
    let interior = (radial * (RADIO_DEL_ENGRANAJE + 1.2)).extend(0.0);
    let cara = if numero.is_multiple_of(3) {
        OXIDO
    } else {
        ACERO_MEDIO
    };
    moldeador.franja(ACERO_MEDIO, &fondo, &frente, interior);
    moldeador.poligono(cara, &frente, interior);
    moldeador.poligono(cara, &fondo, interior);
    let filo = (radial * (RADIO_DEL_ENGRANAJE + 3.25)).extend(0.0);
    moldeador.caja(
        ACERO_GASTADO,
        filo,
        Vec3::new(0.12, 1.6, grueso * 2.05),
        Quat::from_rotation_z(angulo),
    );
}

fn poner_lampara(moldeador: &mut Moldeador, angulo: f32, medio: f32) {
    let lugar = (Vec2::from_angle(angulo) * RADIO_DE_LAS_LAMPARAS).extend(medio + 0.35);
    let giro = Quat::from_rotation_z(angulo);
    moldeador.caja(CARCASA, lugar, Vec3::new(1.8, 1.8, 0.7), giro);
    moldeador.caja(
        LAMPARA,
        lugar + Vec3::Z * 0.55,
        Vec3::new(1.1, 1.1, 0.5),
        giro,
    );
}

fn poner_filos(moldeador: &mut Moldeador, inicio: f32, medio: f32) {
    for lado in [-1.0, 1.0] {
        let borde = inicio * lado;
        let medio_del_filo = (RADIO_INTERIOR + RADIO_DEL_ENGRANAJE) * 0.5;
        let lugar = (Vec2::from_angle(borde) * medio_del_filo).extend(0.0);
        let tamanio = Vec3::new(RADIO_DEL_ENGRANAJE - RADIO_INTERIOR, 0.7, medio * 2.2);
        moldeador.caja(FILO, lugar, tamanio, Quat::from_rotation_z(borde));
    }
}

pub fn sector(
    moldeador: &mut Moldeador,
    tinte: Tinte,
    radios: [f32; 2],
    angulos: [f32; 2],
    medio: f32,
) {
    let punto = |radio: f32, angulo: f32, z: f32| (Vec2::from_angle(angulo) * radio).extend(z);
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
