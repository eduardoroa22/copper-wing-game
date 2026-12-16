use glam::Vec2;

use super::guion::COBRE_DERRIBADA;
use super::{MOMENTO_DE_LOS_ROTULOS, Nivel};
use crate::motor::{Escena, Texto};
use crate::utilidades::avance_entre;

const DURACION_DEL_TITULO: f32 = 4.0;
const INICIO_DEL_AVISO_INICIAL: f32 = 0.5;
const FIN_DEL_AVISO_INICIAL: f32 = 8.0;
const MOMENTO_DEL_AVISO: f32 = 10.0;
const COLOR_DEL_TITULO: [f32; 3] = [0.95, 0.6, 0.3];
const COLOR_DE_ALARMA: [f32; 4] = [1.0, 0.16, 0.1, 1.0];

impl Nivel {
    pub fn escribir(&self, escena: &mut Escena, esta_derribada: bool) {
        let aviso = self
            .itinerario
            .aviso_inicial()
            .filter(|_| self.sector == self.itinerario.primer_sector());
        if let Some(aviso) = aviso {
            self.escribir_el_aviso_inicial(aviso, escena);
        }
        let espera = aviso.map_or(0.0, |_| FIN_DEL_AVISO_INICIAL);
        let tiempo = self.tiempo - espera;
        if let Some(titulo) = self.itinerario.titulo(self.sector)
            && (0.0..DURACION_DEL_TITULO).contains(&tiempo)
        {
            let opacidad =
                1.0 - avance_entre(tiempo, DURACION_DEL_TITULO - 1.0, DURACION_DEL_TITULO);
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

    fn escribir_el_aviso_inicial(&self, aviso: &'static str, escena: &mut Escena) {
        let entra = avance_entre(self.tiempo, INICIO_DEL_AVISO_INICIAL, 1.0);
        let sale = avance_entre(
            self.tiempo,
            FIN_DEL_AVISO_INICIAL - 0.6,
            FIN_DEL_AVISO_INICIAL,
        );
        let opacidad = entra * (1.0 - sale);
        if opacidad > 0.0 {
            let [rojo, verde, azul, _] = COLOR_DE_ALARMA;
            escena.escribir(Texto::centrado(
                aviso,
                Vec2::new(0.0, 0.62),
                0.05,
                [rojo, verde, azul, opacidad],
            ));
        }
    }

    pub fn muestra_los_resultados(&self) -> bool {
        self.esta_terminado() && self.tiempo >= MOMENTO_DE_LOS_ROTULOS
    }
}
