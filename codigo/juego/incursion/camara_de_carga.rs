use glam::Vec3;

use super::contrato::{ESPERA_SIN_REGULADORES, PasoDeIncursion};
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::sucesos::Suceso;

#[derive(Default)]
pub struct CamaraDeCarga {
    tiempo: f32,
    esta_activa: bool,
    esta_despejada: bool,
}

impl CamaraDeCarga {
    pub fn activar(&mut self) {
        *self = Self {
            esta_activa: true,
            ..Self::default()
        };
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        if !self.esta_activa || self.esta_despejada {
            return;
        }
        self.tiempo += paso.delta;
        if self.tiempo >= ESPERA_SIN_REGULADORES {
            self.esta_despejada = true;
            paso.sucesos.push(Suceso::AvisoAnexoTres);
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let _ = (punto, radio);
        None
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        std::iter::empty()
    }

    pub fn fraccion_restante(&self) -> f32 {
        0.0
    }

    pub fn pide_segadores(&self) -> bool {
        false
    }

    pub fn esta_despejada(&self) -> bool {
        self.esta_despejada
    }
}
