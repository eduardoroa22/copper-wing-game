use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use crate::juego::arena::Traslado;
use crate::juego::persecucion::FONDO_VISIBLE;
use crate::motor::{Cinta, PuntoDeCinta};

const ONDAS_MAXIMAS: usize = 12;
const PUNTOS: usize = 40;
const VIDA: f32 = 0.5;
const CRECIMIENTO: f32 = 1.75;
const ARRASTRE_DEL_AVANCE: f32 = 0.6;

struct Onda {
    lugar: Vec3,
    radio: f32,
    giro: Quat,
    edad: f32,
    vida: f32,
    tinte: [f32; 3],
    brillo: f32,
}

#[derive(Default)]
pub struct Ondas {
    lista: Vec<Onda>,
}

impl Ondas {
    pub fn abrir(&mut self, lugar: Vec3, radio: f32, numero: usize, tinte: [f32; 3], brillo: f32) {
        if self.lista.len() >= ONDAS_MAXIMAS {
            self.lista.remove(0);
        }
        let giro = match numero {
            0 => Quat::IDENTITY,
            1 => Quat::from_rotation_x(1.32) * Quat::from_rotation_y(0.2),
            _ => Quat::from_rotation_x(1.0) * Quat::from_rotation_y(-0.9),
        };
        self.lista.push(Onda {
            lugar,
            radio,
            giro,
            edad: -0.05 * numero as f32,
            vida: VIDA + radio * 0.014,
            tinte,
            brillo: brillo.sqrt(),
        });
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for onda in &mut self.lista {
            onda.lugar = traslado.fijo(onda.lugar);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for onda in &mut self.lista {
            onda.edad += delta;
            onda.lugar.z += velocidad_de_avance * ARRASTRE_DEL_AVANCE * delta;
        }
        self.lista
            .retain(|onda| onda.edad < onda.vida && onda.lugar.z <= FONDO_VISIBLE - 3.0);
    }

    pub fn cintas(&self) -> impl Iterator<Item = Cinta> + '_ {
        self.lista.iter().filter(|onda| onda.edad > 0.0).map(trazar)
    }
}

fn trazar(onda: &Onda) -> Cinta {
    let avance = (onda.edad / onda.vida).clamp(0.0, 1.0);
    let abierto = 1.0 - (1.0 - avance).powi(3);
    let radio = onda.radio * (0.2 + CRECIMIENTO * abierto);
    let fuerza = (1.0 - avance).powf(1.6) * 0.7 * onda.brillo;
    let color = [
        onda.tinte[0] * fuerza,
        onda.tinte[1] * fuerza,
        onda.tinte[2] * fuerza,
        0.0,
    ];
    let ancho = onda.radio * 0.075 * (1.0 - 0.75 * avance);
    let puntos = (0..PUNTOS)
        .map(|numero| {
            let angulo = numero as f32 / PUNTOS as f32 * TAU;
            let borde = onda.giro * Vec3::new(angulo.cos(), angulo.sin(), 0.0);
            PuntoDeCinta {
                lugar: onda.lugar + borde * radio,
                ancho,
                color,
            }
        })
        .collect();
    Cinta::cerrada(puntos)
}
