use glam::Vec2;

use super::{AlaDeCobre, Momento, TECLA_DE_PAUSA, TECLA_PARA_SALIR};
use crate::juego::controles::{altura_bajo_los_controles, escribir_controles};
use crate::motor::{Entrada, Escena, Panel, Tecla, Texto};

const VELO_DE_PAUSA: [f32; 4] = [0.01, 0.02, 0.04, 0.6];
const COLOR_DE_PAUSA: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_DE_LAS_OPCIONES: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const PANEL_DE_PAUSA: Panel = Panel {
    centro: Vec2::new(0.0, -0.035),
    medio_tamanio: Vec2::new(0.8, 0.615),
    resaltado: None,
};
const AIRE_BAJO_EL_PANEL: f32 = 0.05;
const TECLA_PARA_SEGUIR: Tecla = Tecla::Enter;

impl AlaDeCobre {
    pub(super) fn actualizar_pausa(&mut self, entrada: &Entrada) {
        if entrada.fue_pulsada(TECLA_PARA_SEGUIR) || entrada.fue_pulsada(TECLA_DE_PAUSA) {
            self.momento = Momento::Partida;
        } else if entrada.fue_pulsada(TECLA_PARA_SALIR) {
            self.partida.volver_a_empezar();
            self.momento = Momento::Portada;
        }
    }

    pub(super) fn componer_pausa(&self, escena: &mut Escena) {
        self.partida.componer(escena);
        escena.borrar_textos();
        escena.retrato = None;
        escena.quitar_ilustraciones();
        escena.interfaz.transmision = None;
        escena.interfaz.velo = VELO_DE_PAUSA;
        escena.interfaz.oculta_indicadores = true;
        escena.interfaz.panel = Some(PANEL_DE_PAUSA);
        escribir_controles(escena);
        let pie = altura_bajo_los_controles() - AIRE_BAJO_EL_PANEL;
        let opciones = [
            ("PAUSA", 0.5, 0.1, COLOR_DE_PAUSA),
            ("ENTER: SEGUIR", pie, 0.045, COLOR_DE_LAS_OPCIONES),
            (
                "ESC: VOLVER AL TÍTULO",
                pie - 0.08,
                0.045,
                COLOR_DE_LAS_OPCIONES,
            ),
        ];
        for (contenido, altura, alto, color) in opciones {
            escena.escribir(Texto::centrado(
                contenido,
                Vec2::new(0.0, altura),
                alto,
                color,
            ));
        }
    }
}
