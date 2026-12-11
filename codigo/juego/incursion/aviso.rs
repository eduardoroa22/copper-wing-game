use super::contrato::PasoDeIncursion;
use crate::motor::{Escena, Secuestro};

#[derive(Default)]
pub struct AvisoAnexoTres {
    tiempo: Option<f32>,
}

impl AvisoAnexoTres {
    pub fn activar(&mut self) {
        self.tiempo = Some(0.0);
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        if let Some(tiempo) = &mut self.tiempo {
            *tiempo += paso.delta;
        }
    }

    pub fn secuestro(&self) -> Option<Secuestro> {
        let _ = self.tiempo;
        None
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let _ = (escena.textos().len(), self.tiempo);
    }
}
