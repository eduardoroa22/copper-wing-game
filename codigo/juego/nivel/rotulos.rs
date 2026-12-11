use glam::Vec2;

use super::guion::{
    AVISO_FINAL, AYUDA_PARA_REPETIR, COBRE_DERRIBADA, NIVEL_COMPLETADO, TITULO_DE_CAMPOS,
    TITULO_DE_COSECHADORA, TITULO_DE_SILOS,
};
use super::guion_de_la_incursion::TITULO_DE_INCURSION;
use super::{MOMENTO_DE_LOS_ROTULOS, Nivel, Sector};
use crate::motor::{Escena, Texto};
use crate::utilidades::avance_entre;

const DURACION_DEL_TITULO: f32 = 4.0;
const MOMENTO_DEL_AVISO: f32 = 10.0;
const COLOR_DEL_TITULO: [f32; 3] = [0.95, 0.6, 0.3];
const COLOR_DE_ALARMA: [f32; 4] = [1.0, 0.16, 0.1, 1.0];
const COLOR_DE_VICTORIA: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const COLOR_DE_AYUDA: [f32; 4] = [0.85, 0.85, 0.85, 1.0];

impl Nivel {
    pub fn escribir(&self, escena: &mut Escena, puntos: u32, esta_derribada: bool) {
        if let Some(titulo) = self.titulo()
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
        if self.tiempo >= MOMENTO_DEL_AVISO {
            escena.escribir(Texto::centrado(
                AVISO_FINAL,
                Vec2::new(0.0, 0.62),
                0.05,
                COLOR_DE_ALARMA,
            ));
        }
        if self.tiempo >= MOMENTO_DE_LOS_ROTULOS {
            let marcador = format!("PUNTOS: {puntos}");
            escena.escribir(Texto::centrado(
                NIVEL_COMPLETADO,
                Vec2::new(0.0, 0.2),
                0.13,
                COLOR_DE_VICTORIA,
            ));
            escena.escribir(Texto::centrado(
                &marcador,
                Vec2::new(0.0, 0.02),
                0.06,
                COLOR_DE_VICTORIA,
            ));
            escena.escribir(Texto::centrado(
                AYUDA_PARA_REPETIR,
                Vec2::new(0.0, -0.12),
                0.04,
                COLOR_DE_AYUDA,
            ));
        }
    }

    fn titulo(&self) -> Option<&'static str> {
        match self.sector {
            Sector::Campos => Some(TITULO_DE_CAMPOS),
            Sector::Silos => Some(TITULO_DE_SILOS),
            Sector::Cosechadora => Some(TITULO_DE_COSECHADORA),
            Sector::Incursion => Some(TITULO_DE_INCURSION),
            Sector::Final => None,
        }
    }
}
