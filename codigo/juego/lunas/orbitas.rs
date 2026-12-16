use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::Luna;
use crate::motor::{Camara, Resplandor};
use crate::utilidades::Azar;

const CAMPO_VISUAL: f32 = 50.0;
const ESTRELLAS: usize = 170;
const HONDURA_DE_LAS_ESTRELLAS: f32 = 90.0;
const SEMILLA_DE_LAS_ESTRELLAS: u32 = 815;
const PASOS_DE_LA_RUTA: usize = 13;
const PANDEO_DE_LA_RUTA: f32 = 1.6;
const HOLGURA_DE_LA_RUTA: f32 = 0.6;
const GIRO_DE_LAS_LUNAS: f32 = 0.09;
const INCLINACION: f32 = 0.35;
const CAIDA_DEL_ANILLO: f32 = 1.35;
const RADIO_DEL_ANILLO: f32 = 1.45;
const RADIO_DE_LA_MALLA_DEL_ANILLO: f32 = 62.0;
const LUGAR_DE_LA_BALIZA: Vec3 = Vec3::new(0.35, 0.3, 0.9);
const RITMO_DEL_TITILEO: f32 = 0.9;

#[derive(Clone, Copy)]
pub struct Orbita {
    pub lugar: Vec3,
    pub radio: f32,
}

pub fn orbita_de(luna: Luna) -> Orbita {
    let (lugar, radio) = match luna {
        Luna::Verdeluz => (Vec3::new(-11.5, 1.4, -27.0), 3.1),
        Luna::Vecina => (Vec3::new(-2.6, -1.3, -24.0), 2.2),
        Luna::Seca => (Vec3::new(6.4, 2.4, -28.0), 1.9),
        Luna::Lejana => (Vec3::new(14.6, -0.6, -32.0), 1.6),
    };
    Orbita { lugar, radio }
}

impl Orbita {
    pub fn transformacion(&self, tiempo: f32) -> Mat4 {
        Mat4::from_translation(self.lugar)
            * Mat4::from_rotation_z(INCLINACION)
            * Mat4::from_rotation_y(tiempo * GIRO_DE_LAS_LUNAS)
            * Mat4::from_scale(Vec3::splat(self.radio))
    }

    pub fn anillo(&self, tiempo: f32) -> Mat4 {
        let vuelta = Mat4::from_rotation_z(tiempo * GIRO_DE_LAS_LUNAS);
        Mat4::from_translation(self.lugar)
            * Mat4::from_rotation_z(INCLINACION)
            * Mat4::from_rotation_x(CAIDA_DEL_ANILLO)
            * vuelta
            * Mat4::from_scale(Vec3::splat(
                self.radio * RADIO_DEL_ANILLO / RADIO_DE_LA_MALLA_DEL_ANILLO,
            ))
    }

    pub fn baliza(&self) -> Vec3 {
        self.lugar + LUGAR_DE_LA_BALIZA.normalize() * self.radio * 1.04
    }

    pub fn puesto_de_cobre(&self) -> Vec3 {
        self.lugar + Vec3::new(0.0, self.radio + 1.9, 2.0)
    }

    pub fn lugar_del_nombre(&self) -> Vec3 {
        self.lugar - Vec3::Y * (self.radio + 0.5)
    }
}

pub fn camara_del_mapa(tiempo: f32) -> Camara {
    Camara {
        posicion: Vec3::new(
            (tiempo * 0.23).sin() * 0.35,
            (tiempo * 0.31).sin() * 0.2,
            0.0,
        ),
        objetivo: Vec3::new(0.0, 0.0, -30.0),
        campo_visual: CAMPO_VISUAL.to_radians(),
        plano_cercano: 0.2,
        plano_lejano: 400.0,
        alabeo: 0.0,
    }
}

pub fn puntos_de_la_ruta(desde: Luna, hasta: Luna) -> impl Iterator<Item = (f32, Vec3)> {
    let (salida, llegada) = (orbita_de(desde), orbita_de(hasta));
    let rumbo = (llegada.lugar - salida.lugar).normalize_or(Vec3::X);
    let inicio = salida.lugar + rumbo * (salida.radio + HOLGURA_DE_LA_RUTA);
    let fin = llegada.lugar - rumbo * (llegada.radio + HOLGURA_DE_LA_RUTA);
    (0..PASOS_DE_LA_RUTA).map(move |paso| {
        let avance = paso as f32 / (PASOS_DE_LA_RUTA - 1) as f32;
        let pandeo = (avance * PI).sin() * PANDEO_DE_LA_RUTA;
        (avance, inicio.lerp(fin, avance) - Vec3::Y * pandeo)
    })
}

struct Estrella {
    lugar: Vec3,
    tamanio: f32,
    fase: f32,
}

pub struct Estrellas(Vec<Estrella>);

impl Estrellas {
    pub fn sembrar(centro_del_gigante: Vec2, radio_del_gigante: f32) -> Self {
        let mut azar = Azar::nuevo(SEMILLA_DE_LAS_ESTRELLAS);
        let medio_alto = HONDURA_DE_LAS_ESTRELLAS * (CAMPO_VISUAL.to_radians() * 0.5).tan();
        let sembradas = (0..ESTRELLAS).filter_map(|_| {
            let punto = Vec2::new(azar.entre(-2.4, 2.4), azar.entre(-1.05, 1.05));
            let estrella = Estrella {
                lugar: (punto * medio_alto).extend(-HONDURA_DE_LAS_ESTRELLAS),
                tamanio: azar.entre(0.12, 0.34),
                fase: azar.entre(0.0, 6.0),
            };
            (punto.distance(centro_del_gigante) > radio_del_gigante).then_some(estrella)
        });
        Self(sembradas.collect())
    }

    pub fn brillos(&self, tiempo: f32) -> impl Iterator<Item = Resplandor> {
        self.0.iter().map(move |estrella| {
            let titileo = 0.75 + 0.25 * (tiempo * RITMO_DEL_TITILEO + estrella.fase).sin();
            let color = [0.9, 0.95, 0.85, 0.8 * titileo];
            Resplandor::redondo(estrella.lugar, estrella.tamanio, color)
        })
    }
}
