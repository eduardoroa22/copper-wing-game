use glam::Vec3;

use crate::juego::arena::Traslado;
use crate::motor::{Cinta, PuntoDeCinta};

const VIDA: f32 = 0.4;
const OPACIDAD_MAXIMA: f32 = 0.45;
const COBERTURA: f32 = 0.3;
const ANCHO_RELATIVO: f32 = 0.06;
const FONDO_MAXIMO: f32 = 4.0;
const DESVANECIDO_DEL_FONDO: f32 = 2.5;
const FUERZA_MINIMA: f32 = 0.01;
const COLOR: [f32; 3] = [0.8, 0.97, 0.94];
pub const PUNTAS_DEL_MODELO: [Vec3; 2] = [
    Vec3::new(0.495, -0.123, 0.03),
    Vec3::new(-0.495, -0.123, 0.03),
];

struct Rastro {
    lugar: Vec3,
    edad: f32,
    fuerza: f32,
    ancho: f32,
}

pub struct Puntas {
    pub lugares: [Vec3; 2],
    pub fuerza: f32,
    pub tamanio: f32,
}

#[derive(Default)]
pub struct Estelas {
    lados: [Vec<Rastro>; 2],
    hasta_la_muestra: f32,
}

impl Estelas {
    pub fn trasladar(&mut self, traslado: &Traslado) {
        for rastro in self.lados.iter_mut().flatten() {
            rastro.lugar = traslado.solidario(rastro.lugar);
        }
    }

    pub fn actualizar(
        &mut self,
        puntas: Option<&Puntas>,
        retroceso: f32,
        intervalo: f32,
        delta: f32,
    ) {
        for lado in &mut self.lados {
            for rastro in lado.iter_mut() {
                rastro.edad += delta;
                rastro.lugar.z += retroceso * delta;
            }
            lado.retain(|rastro| rastro.edad < VIDA && rastro.lugar.z < FONDO_MAXIMO);
        }
        let Some(puntas) = puntas else {
            return;
        };
        self.hasta_la_muestra -= delta;
        let toca_muestra = self.hasta_la_muestra <= 0.0;
        if toca_muestra {
            self.hasta_la_muestra = intervalo;
        }
        for (lado, lugar) in self.lados.iter_mut().zip(puntas.lugares) {
            let nuevo = Rastro {
                lugar,
                edad: 0.0,
                fuerza: puntas.fuerza.clamp(0.0, 1.0),
                ancho: ANCHO_RELATIVO * puntas.tamanio,
            };
            match lado.last_mut() {
                Some(ultimo) if !toca_muestra => *ultimo = nuevo,
                _ => lado.push(nuevo),
            }
        }
    }

    pub fn cintas(&self, pasos: usize) -> impl Iterator<Item = Cinta> + '_ {
        self.lados.iter().filter_map(move |lado| {
            let visible = lado.iter().any(|rastro| rastro.fuerza > FUERZA_MINIMA);
            (visible && lado.len() > 1)
                .then(|| Cinta::abierta(lado.iter().map(punto_de).collect()).suavizada(pasos))
        })
    }
}

fn punto_de(rastro: &Rastro) -> PuntoDeCinta {
    let cerca = ((FONDO_MAXIMO - rastro.lugar.z) / DESVANECIDO_DEL_FONDO).clamp(0.0, 1.0);
    let vivo = (1.0 - rastro.edad / VIDA).clamp(0.0, 1.0) * rastro.fuerza * cerca;
    let opacidad = OPACIDAD_MAXIMA * vivo;
    PuntoDeCinta {
        lugar: rastro.lugar,
        ancho: rastro.ancho * vivo,
        color: [
            COLOR[0] * opacidad,
            COLOR[1] * opacidad,
            COLOR[2] * opacidad,
            opacidad * COBERTURA,
        ],
    }
}
