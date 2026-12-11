use glam::Vec3;

use super::contrato::{ChoqueInterior, DURACION_DE_LA_FUGA, PasoDeIncursion};
use crate::utilidades::avance_entre;

const INICIO_DE_LA_APERTURA: f32 = 0.35;

#[derive(Default)]
pub struct FugaInterior {
    tiempo: f32,
    esta_activa: bool,
}

impl FugaInterior {
    pub fn activar(&mut self) {
        *self = Self {
            esta_activa: true,
            ..Self::default()
        };
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        if self.esta_activa {
            self.tiempo += paso.delta;
        }
    }

    pub fn evaluar_choque(&mut self, lugar: Vec3, radio: f32) -> Option<ChoqueInterior> {
        let _ = (lugar, radio);
        None
    }

    pub fn apertura_de_salida(&self) -> f32 {
        if !self.esta_activa {
            return 0.0;
        }
        let inicio = DURACION_DE_LA_FUGA * INICIO_DE_LA_APERTURA;
        avance_entre(self.tiempo, inicio, DURACION_DE_LA_FUGA)
    }

    pub fn termino(&self) -> bool {
        self.esta_activa && self.tiempo >= DURACION_DE_LA_FUGA
    }
}
