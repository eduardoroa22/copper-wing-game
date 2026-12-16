use std::f32::consts::TAU;

use glam::Vec3;

use super::tobera::Tobera;
use crate::juego::arena::Traslado;
use crate::motor::{Cinta, PuntoDeCinta};

const ANILLOS_POR_ARRANQUE: u32 = 3;
const PAUSA_ENTRE_ANILLOS: f32 = 0.09;
const VIDA: f32 = 0.5;
const VELOCIDAD: f32 = 7.0;
const RADIO_INICIAL: f32 = 0.12;
const CRECIMIENTO: f32 = 0.5;
const ANCHO_INICIAL: f32 = 0.07;
const PUNTOS_POR_ANILLO: usize = 24;
const COLOR: [f32; 3] = [0.35, 1.0, 0.9];

struct Anillo {
    tobera: Tobera,
    edad: f32,
}

#[derive(Default)]
pub struct Anillos {
    anillos: Vec<Anillo>,
    pendientes: u32,
    espera: f32,
}

impl Anillos {
    pub fn arrancar(&mut self) {
        self.pendientes = ANILLOS_POR_ARRANQUE;
        self.espera = 0.0;
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for anillo in &mut self.anillos {
            let tobera = &mut anillo.tobera;
            tobera.lugar = traslado.solidario(tobera.lugar);
            tobera.atras = traslado.girar(tobera.atras);
            tobera.derecha = traslado.girar(tobera.derecha);
            tobera.arriba = traslado.girar(tobera.arriba);
        }
    }

    pub fn actualizar(&mut self, toberas: &[Tobera], retroceso: f32, delta: f32) {
        for anillo in &mut self.anillos {
            anillo.edad += delta;
            let rumbo = anillo.tobera.atras * VELOCIDAD + Vec3::Z * retroceso;
            anillo.tobera.lugar += rumbo * delta;
        }
        self.anillos.retain(|anillo| anillo.edad < VIDA);
        if toberas.is_empty() {
            self.pendientes = 0;
            return;
        }
        self.espera -= delta;
        if self.pendientes > 0 && self.espera <= 0.0 {
            self.pendientes -= 1;
            self.espera = PAUSA_ENTRE_ANILLOS;
            self.anillos.extend(toberas.iter().map(|tobera| Anillo {
                tobera: *tobera,
                edad: 0.0,
            }));
        }
    }

    pub fn cintas(&self) -> impl Iterator<Item = Cinta> + '_ {
        self.anillos.iter().map(cinta_de)
    }
}

fn cinta_de(anillo: &Anillo) -> Cinta {
    let avance = (anillo.edad / VIDA).clamp(0.0, 1.0);
    let tobera = &anillo.tobera;
    let radio = (RADIO_INICIAL + CRECIMIENTO * avance) * tobera.tamanio;
    let ancho = ANCHO_INICIAL * tobera.tamanio * (1.0 - 0.6 * avance);
    let fuerza = (1.0 - avance).powf(1.5);
    let color = [COLOR[0] * fuerza, COLOR[1] * fuerza, COLOR[2] * fuerza, 0.0];
    let puntos = (0..PUNTOS_POR_ANILLO)
        .map(|indice| {
            let angulo = indice as f32 / PUNTOS_POR_ANILLO as f32 * TAU;
            let borde = tobera.derecha * angulo.cos() + tobera.arriba * angulo.sin();
            PuntoDeCinta {
                lugar: tobera.lugar + borde * radio,
                ancho,
                color,
            }
        })
        .collect();
    Cinta::cerrada(puntos)
}
