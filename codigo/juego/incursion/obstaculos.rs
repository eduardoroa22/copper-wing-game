use glam::Vec3;

use super::contrato::{ChoqueInterior, PasoDeIncursion};
use crate::juego::amenazas::{Baja, Blanco};

#[derive(Default)]
pub struct ObstaculosInteriores {
    tiempo: f32,
}

impl ObstaculosInteriores {
    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion, tiempo_en_el_conducto: f32) {
        let _ = paso.delta;
        self.tiempo = tiempo_en_el_conducto;
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let _ = (punto, radio, self.tiempo);
        None
    }

    pub fn evaluar_choque(&mut self, lugar: Vec3, radio: f32) -> Option<ChoqueInterior> {
        let _ = (lugar, radio);
        None
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        std::iter::empty()
    }
}
