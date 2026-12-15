use glam::Vec2;

use super::guion::COBRE_DERRIBADA;
use super::{MOMENTO_DE_LOS_ROTULOS, Nivel};
use crate::motor::{Escena, Texto};
use crate::utilidades::avance_entre;

const DURACION_DEL_TITULO: f32 = 4.0;
const MOMENTO_DEL_AVISO: f32 = 10.0;
const COLOR_DEL_TITULO: [f32; 3] = [0.95, 0.6, 0.3];
const COLOR_DE_ALARMA: [f32; 4] = [1.0, 0.16, 0.1, 1.0];

impl Nivel {
    pub fn escribir(&self, escena: &mut Escena, esta_derribada: bool) {
        if let Some(titulo) = self.itinerario.titulo(self.sector)
            && self.tiempo < DURACION_DEL_TITULO
        {
            let opacidad =
                1.0 - avance_entre(self.tiempo, DURACION_DEL_TITULO - 1.0, DURACION_DEL_TITULO);
            let [rojo, verde, azul] = COLOR_DEL_TITULO;
            let color = [rojo, verde, azul, opacidad];
            escena.escribir(Texto::centrado(titulo, Vec2::new(0.0, 0.55), 0.07, color));
        }
        if esta_derribada {
            escena.escribir(Texto::centrado(
                COBRE_DERRIBADA,
                Vec2::new(0.0, 0.2),
                0.11,
                COLOR_DE_ALARMA,
            ));
        }
        if !self.esta_terminado() {
            return;
        }
        if (MOMENTO_DEL_AVISO..MOMENTO_DE_LOS_ROTULOS).contains(&self.tiempo) {
            escena.escribir(Texto::centrado(
                self.itinerario.aviso_final(),
                Vec2::new(0.0, 0.62),
                0.05,
                COLOR_DE_ALARMA,
            ));
        }
    }

    pub fn muestra_los_resultados(&self) -> bool {
        self.esta_terminado() && self.tiempo >= MOMENTO_DE_LOS_ROTULOS
    }
}
