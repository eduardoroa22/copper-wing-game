use glam::Vec3;

use super::PasoDeDrenadora;
use super::medidas::{Postura, RADIO_DE_LA_VALVULA, RADIO_DEL_VISOR, VALVULA, VISORES};
use crate::juego::piezas::{DURACION_DEL_DESTELLO, apagar_destello};
use crate::juego::sucesos::Suceso;

pub const VIDA_DE_UN_VISOR: u32 = 32;
const RESPIRO: f32 = 6.5;
const CERRADA: f32 = 3.4;
const ABIERTA: f32 = 4.2;
const TRABADA: f32 = 8.5;
const ESPERA_DEL_ABANICO: f32 = 1.15;
const ESPERA_CON_LA_VALVULA_TRABADA: f32 = 1.6;
const TIROS_DEL_ABANICO: i32 = 2;
const ANGULO_DEL_ABANICO: f32 = 0.16;
const RAPIDEZ_DEL_ABANICO: f32 = 98.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Valvula {
    Cerrada,
    Abierta,
    Trabada,
}

pub struct Deposito {
    pub valvula: Valvula,
    reloj: f32,
    pub visores: [u32; 3],
    pub destello: f32,
    espera: f32,
    origen: usize,
}

impl Default for Deposito {
    fn default() -> Self {
        Self {
            valvula: Valvula::Cerrada,
            reloj: -RESPIRO,
            visores: [VIDA_DE_UN_VISOR; 3],
            destello: 0.0,
            espera: ESPERA_DEL_ABANICO,
            origen: 0,
        }
    }
}

impl Deposito {
    pub fn revento(&self) -> bool {
        self.visores.iter().all(|vida| *vida == 0)
    }

    pub fn vida(&self) -> u32 {
        self.visores.iter().sum()
    }

    pub fn actualizar(&mut self, postura: &Postura, paso: &mut PasoDeDrenadora) {
        self.reloj += paso.delta;
        apagar_destello(&mut self.destello, paso.delta);
        let (duracion, siguiente) = match self.valvula {
            Valvula::Cerrada => (CERRADA, Valvula::Abierta),
            Valvula::Abierta => (ABIERTA, Valvula::Cerrada),
            Valvula::Trabada => (TRABADA, Valvula::Cerrada),
        };
        let enredada = paso.atrapa(postura.punto(VALVULA));
        if self.valvula == Valvula::Abierta && enredada {
            self.pasar_a(Valvula::Trabada);
            paso.sucesos.push(Suceso::ValvulaTrabada);
        } else if self.reloj >= duracion {
            self.pasar_a(siguiente);
            if siguiente == Valvula::Abierta {
                paso.sucesos.push(Suceso::ValvulaAbierta);
            }
        }
        self.espera -= paso.delta;
        if self.espera <= 0.0 && !paso.hay_tregua {
            self.espera = if self.valvula == Valvula::Trabada {
                ESPERA_CON_LA_VALVULA_TRABADA
            } else {
                ESPERA_DEL_ABANICO
            };
            self.origen = (self.origen + 1) % VISORES.len();
            let origen = postura.punto(VISORES[self.origen]);
            paso.tirar_en_abanico(
                origen,
                RAPIDEZ_DEL_ABANICO,
                TIROS_DEL_ABANICO,
                ANGULO_DEL_ABANICO,
            );
        }
    }

    fn pasar_a(&mut self, valvula: Valvula) {
        self.valvula = valvula;
        self.reloj = 0.0;
    }

    pub fn recibir_disparo(
        &mut self,
        postura: &Postura,
        punto: Vec3,
        radio: f32,
    ) -> Option<(Vec3, bool)> {
        if self.valvula != Valvula::Trabada {
            return None;
        }
        let visor = (0..VISORES.len()).find(|visor| {
            let lugar = postura.punto(VISORES[*visor]);
            self.visores[*visor] > 0 && lugar.distance(punto) <= RADIO_DEL_VISOR + radio
        })?;
        self.visores[visor] -= 1;
        self.destello = DURACION_DEL_DESTELLO;
        Some((postura.punto(VISORES[visor]), self.visores[visor] == 0))
    }

    pub fn apertura(&self) -> f32 {
        match self.valvula {
            Valvula::Cerrada => 0.0,
            Valvula::Abierta => (self.reloj * 2.5).min(1.0),
            Valvula::Trabada => 1.0,
        }
    }

    pub fn toca_la_valvula(&self, postura: &Postura, punto: Vec3, radio: f32) -> bool {
        postura.punto(VALVULA).distance(punto) <= RADIO_DE_LA_VALVULA + radio
    }
}
