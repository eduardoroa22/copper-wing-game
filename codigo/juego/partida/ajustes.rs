use super::Partida;
use crate::juego::carga::ModoDeDisparo;
use crate::juego::hangar::{Aeronave, Granero};
use crate::motor::Presupuesto;

impl Partida {
    pub fn aplicar_presupuesto(&mut self, presupuesto: Presupuesto) {
        self.simulacion.aplicar_presupuesto(presupuesto);
    }

    pub fn fijar_efectos_de_velocidad(&mut self, activos: bool) {
        self.simulacion.fijar_efectos_de_velocidad(activos);
    }

    pub fn fijar_sensibilidad(&mut self, sensibilidad: f32) {
        self.simulacion.fijar_sensibilidad(sensibilidad);
    }

    pub fn fijar_disparo_continuo(&mut self, activo: bool) {
        let modo = if activo {
            ModoDeDisparo::Continuo
        } else {
            ModoDeDisparo::Rafaga
        };
        self.simulacion.fijar_modo_de_disparo(modo);
    }

    pub fn granero(&self) -> &Granero {
        &self.granero
    }

    pub fn granero_mut(&mut self) -> &mut Granero {
        &mut self.granero
    }

    pub fn equipar(&mut self, aeronave: Aeronave) {
        self.simulacion.equipar(aeronave);
    }
}
