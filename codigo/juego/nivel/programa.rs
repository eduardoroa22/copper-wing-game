use glam::Vec2;

use crate::juego::amenazas::{Amenazas, Numero};
use crate::juego::sucesos::Suceso;

#[derive(Default)]
pub struct Programa {
    numeros: Vec<(f32, Numero)>,
    lanzados: usize,
}

impl Programa {
    pub fn con(numeros: Vec<(f32, Numero)>) -> Self {
        Self {
            numeros,
            lanzados: 0,
        }
    }

    pub fn lanzar_pendientes(
        &mut self,
        tiempo: f32,
        amenazas: &mut Amenazas,
        objetivo: Vec2,
        sucesos: &mut Vec<Suceso>,
    ) {
        while let Some((momento, numero)) = self.numeros.get(self.lanzados) {
            if *momento > tiempo {
                break;
            }
            amenazas.lanzar(*numero, objetivo, sucesos);
            self.lanzados += 1;
        }
    }
}
