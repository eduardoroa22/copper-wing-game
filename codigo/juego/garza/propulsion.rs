use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec3};

use crate::motor::{Cinta, Escena, Pluma, PuntoDeCinta, Resplandor};

const ESCAPES: [Vec3; 2] = [
    Vec3::new(-0.27, -0.02, -0.31),
    Vec3::new(0.27, -0.02, -0.31),
];
const COLOR_DEL_AIRE: [f32; 3] = [0.42, 0.62, 0.62];
const COLOR_DE_LA_ESTELA: [f32; 3] = [0.75, 0.95, 0.9];
const COLOR_DEL_ESCAPE: [f32; 3] = [1.0, 0.5, 0.16];
const COLOR_DEL_HUMO: [f32; 3] = [0.32, 0.29, 0.26];
const COLOR_DEL_DISCO: [f32; 3] = [0.5, 0.36, 0.24];
const LARGO_DEL_CHORRO: f32 = 0.5;
const LARGO_EXTRA_DEL_CHORRO: f32 = 1.0;
const PUNTOS_DE_LA_HELICOIDE: usize = 56;
const VUELTAS_DE_LA_HELICOIDE: f32 = 1.25;
const LARGO_DE_LA_HELICOIDE: f32 = 1.7;
const ANCHO_DE_LA_HELICOIDE: f32 = 0.018;
const LARGO_DEL_ESCAPE: f32 = 0.2;
const RADIO_DEL_ESCAPE: f32 = 0.045;
const BOCANADAS_POR_ESCAPE: usize = 5;
const RITMO_DEL_HUMO: f32 = 1.5;
const RITMO_DE_LA_LLAMA: f32 = 9.0;
const VELOCIDAD_DEL_CHORRO: f32 = 12.0;

pub struct Soplo {
    pub nave: Mat4,
    pub eje: Vec3,
    pub radio: f32,
    pub empuje: f32,
    pub giro: f32,
    pub tiempo: f32,
}

impl Soplo {
    fn tamanio(&self) -> f32 {
        self.nave.transform_vector3(Vec3::X).length()
    }

    fn atras(&self) -> Vec3 {
        self.nave
            .transform_vector3(Vec3::NEG_Z)
            .normalize_or(Vec3::Z)
    }

    fn fuerza(&self) -> f32 {
        self.empuje.clamp(0.0, 1.0)
    }
}

pub fn componer_la_propulsion(soplo: &Soplo, escena: &mut Escena) {
    escena.agregar_pluma(chorro_de_aire(soplo));
    for inicio in [0.0, PI] {
        escena.agregar_cinta(helicoide(soplo, inicio));
    }
    escena.agregar_resplandor(disco(soplo));
    for escape in ESCAPES {
        escena.agregar_pluma(llama_del_escape(soplo, escape));
    }
    escena.agregar_resplandores(humo(soplo));
}

fn chorro_de_aire(soplo: &Soplo) -> Pluma {
    let fuerza = soplo.fuerza();
    let largo = (LARGO_DEL_CHORRO + LARGO_EXTRA_DEL_CHORRO * fuerza) * soplo.tamanio();
    Pluma::nueva(
        soplo.nave.transform_point3(soplo.eje),
        soplo.atras() * largo,
        soplo.radio * 0.9 * soplo.tamanio(),
        aditivo(COLOR_DEL_AIRE, 0.1 + 0.28 * fuerza),
    )
    .con_fase(soplo.tiempo * VELOCIDAD_DEL_CHORRO)
    .con_turbulencia(1.0)
}

fn helicoide(soplo: &Soplo, inicio: f32) -> Cinta {
    let fuerza = soplo.fuerza();
    let largo = LARGO_DE_LA_HELICOIDE * (0.35 + 0.65 * fuerza);
    let puntos = (0..PUNTOS_DE_LA_HELICOIDE)
        .map(|indice| {
            let avance = indice as f32 / (PUNTOS_DE_LA_HELICOIDE - 1) as f32;
            let angulo = soplo.giro + inicio - avance * VUELTAS_DE_LA_HELICOIDE * TAU;
            let radio = soplo.radio * (0.96 + 0.3 * avance);
            let local =
                soplo.eje + Vec3::new(angulo.cos() * radio, angulo.sin() * radio, -largo * avance);
            let brillo = (1.0 - avance).powf(1.4) * (0.08 + 0.4 * fuerza);
            PuntoDeCinta {
                lugar: soplo.nave.transform_point3(local),
                ancho: ANCHO_DE_LA_HELICOIDE * soplo.tamanio() * (1.0 + avance),
                color: aditivo(COLOR_DE_LA_ESTELA, brillo),
            }
        })
        .collect();
    Cinta::abierta(puntos)
}

fn disco(soplo: &Soplo) -> Resplandor {
    Resplandor::redondo(
        soplo.nave.transform_point3(soplo.eje),
        soplo.radio * 1.25 * soplo.tamanio(),
        aditivo(COLOR_DEL_DISCO, 0.1 + 0.16 * soplo.fuerza()),
    )
}

fn llama_del_escape(soplo: &Soplo, escape: Vec3) -> Pluma {
    let fuerza = soplo.fuerza();
    let latido = 1.0 + 0.16 * (soplo.tiempo * RITMO_DE_LA_LLAMA * TAU + escape.x * 9.0).sin();
    Pluma::nueva(
        soplo.nave.transform_point3(escape),
        soplo.atras() * LARGO_DEL_ESCAPE * (0.3 + fuerza) * latido * soplo.tamanio(),
        RADIO_DEL_ESCAPE * soplo.tamanio(),
        aditivo(COLOR_DEL_ESCAPE, 0.35 + 0.65 * fuerza),
    )
    .con_fase(soplo.tiempo * VELOCIDAD_DEL_CHORRO)
    .con_turbulencia(0.5)
}

fn humo(soplo: &Soplo) -> impl Iterator<Item = Resplandor> + '_ {
    let tamanio = soplo.tamanio();
    ESCAPES.into_iter().flat_map(move |escape| {
        (0..BOCANADAS_POR_ESCAPE).map(move |indice| {
            let reparto = indice as f32 / BOCANADAS_POR_ESCAPE as f32;
            let edad = (soplo.tiempo * RITMO_DEL_HUMO + reparto + escape.x).rem_euclid(1.0);
            let deriva = soplo.atras() * (0.1 + 0.9 * edad) + Vec3::Y * 0.22 * edad;
            let cobertura = (1.0 - edad).powf(1.6) * (0.12 + 0.24 * soplo.fuerza());
            let [rojo, verde, azul] = COLOR_DEL_HUMO;
            Resplandor::redondo(
                soplo.nave.transform_point3(escape) + deriva * tamanio,
                (0.04 + 0.13 * edad) * tamanio,
                [
                    rojo * cobertura,
                    verde * cobertura,
                    azul * cobertura,
                    cobertura,
                ],
            )
        })
    })
}

fn aditivo(color: [f32; 3], brillo: f32) -> [f32; 4] {
    [color[0] * brillo, color[1] * brillo, color[2] * brillo, 0.0]
}
