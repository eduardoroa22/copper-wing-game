use glam::Vec3;

use crate::juego::arena::Traslado;
use crate::motor::Resplandor;
use crate::utilidades::Azar;

pub const CHIMENEA_DEL_MODELO: Vec3 = Vec3::new(-0.03, 0.27, 0.17);
const PAUSA_EN_CRUCERO: f32 = 0.32;
const PAUSA_EN_TURBO: f32 = 0.08;
const BOCANADAS_DEL_ARRANQUE: u32 = 4;
const VIDA: f32 = 0.9;
const SUBIDA: f32 = 1.6;
const ARRASTRE: f32 = 0.35;
const RADIO_INICIAL: f32 = 0.08;
const RADIO_FINAL: f32 = 0.38;
const COBERTURA_EN_CRUCERO: f32 = 0.42;
const COBERTURA_EN_TURBO: f32 = 0.62;
const COLOR: [f32; 3] = [0.34, 0.31, 0.28];
const SEMILLA: u32 = 4242;

struct Bocanada {
    lugar: Vec3,
    deriva: Vec3,
    edad: f32,
    tamanio: f32,
    cobertura: f32,
}

pub struct Chimenea {
    pub lugar: Vec3,
    pub tamanio: f32,
    pub turbo: f32,
}

pub struct Humo {
    bocanadas: Vec<Bocanada>,
    espera: f32,
    rafaga: u32,
    azar: Azar,
}

impl Default for Humo {
    fn default() -> Self {
        Self {
            bocanadas: Vec::new(),
            espera: 0.0,
            rafaga: 0,
            azar: Azar::nuevo(SEMILLA),
        }
    }
}

impl Humo {
    pub fn toser(&mut self) {
        self.rafaga = BOCANADAS_DEL_ARRANQUE;
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for bocanada in &mut self.bocanadas {
            bocanada.lugar = traslado.solidario(bocanada.lugar);
        }
    }

    pub fn actualizar(
        &mut self,
        chimenea: Option<&Chimenea>,
        retroceso: f32,
        densidad: f32,
        delta: f32,
    ) {
        for bocanada in &mut self.bocanadas {
            bocanada.edad += delta;
            let empuje = Vec3::Y * SUBIDA + Vec3::Z * retroceso * ARRASTRE + bocanada.deriva;
            bocanada.lugar += empuje * delta;
        }
        self.bocanadas.retain(|bocanada| bocanada.edad < VIDA);
        let Some(chimenea) = chimenea else {
            return;
        };
        self.espera -= delta;
        if self.espera > 0.0 && self.rafaga == 0 {
            return;
        }
        let turbo = chimenea.turbo.clamp(0.0, 1.0);
        let pausa = PAUSA_EN_CRUCERO + (PAUSA_EN_TURBO - PAUSA_EN_CRUCERO) * turbo;
        self.espera = pausa / densidad.max(0.1);
        self.rafaga = self.rafaga.saturating_sub(1);
        let deriva = Vec3::new(self.azar.entre(-0.4, 0.4), 0.0, self.azar.entre(-0.3, 0.3));
        self.bocanadas.push(Bocanada {
            lugar: chimenea.lugar,
            deriva,
            edad: 0.0,
            tamanio: chimenea.tamanio,
            cobertura: COBERTURA_EN_CRUCERO + (COBERTURA_EN_TURBO - COBERTURA_EN_CRUCERO) * turbo,
        });
    }

    pub fn resplandores(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.bocanadas.iter().map(|bocanada| {
            let avance = (bocanada.edad / VIDA).clamp(0.0, 1.0);
            let radio =
                (RADIO_INICIAL + (RADIO_FINAL - RADIO_INICIAL) * avance.sqrt()) * bocanada.tamanio;
            let cobertura = bocanada.cobertura * (1.0 - avance).powf(1.5);
            Resplandor::redondo(
                bocanada.lugar,
                radio,
                [
                    COLOR[0] * cobertura,
                    COLOR[1] * cobertura,
                    COLOR[2] * cobertura,
                    cobertura,
                ],
            )
        })
    }
}
