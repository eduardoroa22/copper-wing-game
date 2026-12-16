use glam::Vec3;

use super::conducta::{DURACION_DEL_AVISO, Estado, RAPIDEZ_DE_LLEGADA, Trillador};
use super::cuerpo::Postura;
use crate::juego::arena::pilotaje::{ALTURA_MAXIMA, INICIO_DEL_VIRAJE};
use crate::juego::arena::presa::Presa;
use crate::utilidades::{factor_de_suavizado, girar_hacia};

const DISTANCIA_DE_ACECHO: f32 = 125.0;
const DISTANCIA_DE_RESPETO: f32 = 80.0;
const EMPUJE_DE_RESPETO: f32 = 420.0;
const VAIVEN: f32 = 26.0;
const RITMO_DEL_VAIVEN: f32 = 0.8;
const RAPIDEZ_DE_ACECHO: f32 = 108.0;
const RAPIDEZ_DE_EMBESTIDA: f32 = 135.0;
const GIRO_AL_ACECHAR: f32 = 1.7;
const GIRO_AL_APUNTAR: f32 = 3.0;
const GIRO_AL_FRENAR: f32 = 0.5;
const PUNTERIA_FIJA: f32 = 0.35;
const ALTURA_MAS_BAJA: f32 = 2.0;
const ALTURA_MAS_ALTA: f32 = ALTURA_MAXIMA - 15.0;
const ALABEO_POR_GIRO: f32 = 0.3;

struct Rumbo {
    velocidad: Vec3,
    agilidad: f32,
    giro: f32,
    mira: Vec3,
}

impl Trillador {
    pub(super) fn moverse(&mut self, presa: &Presa, delta: f32) {
        let orden = self.orden_de_vuelo(presa);
        self.velocidad +=
            (orden.velocidad - self.velocidad) * factor_de_suavizado(orden.agilidad, delta);
        let antes = self.rumbo;
        self.rumbo = girar_hacia(self.rumbo, orden.mira, orden.giro * delta);
        let lado = antes.cross(self.rumbo).y / delta.max(1e-4);
        self.alabeo += (-lado * ALABEO_POR_GIRO - self.alabeo) * factor_de_suavizado(4.0, delta);
        let mut lugar = self.postura.lugar + self.velocidad * delta;
        lugar.y = lugar.y.clamp(ALTURA_MAS_BAJA, ALTURA_MAS_ALTA);
        self.postura = Postura::mirando_a(lugar, self.rumbo, self.alabeo);
    }

    fn orden_de_vuelo(&self, presa: &Presa) -> Rumbo {
        let lugar = self.postura.lugar;
        let hacia = presa.lugar - lugar;
        match self.estado {
            Estado::Llegada => Rumbo {
                velocidad: hacia.normalize_or(self.rumbo) * RAPIDEZ_DE_LLEGADA,
                agilidad: 3.0,
                giro: GIRO_AL_ACECHAR,
                mira: hacia,
            },
            Estado::Acecho | Estado::Puas { .. } => {
                let deseada = (self.puesto_de_acecho(presa) - lugar) * 1.4
                    + presa.velocidad
                    + self.apartarse_de(presa);
                Rumbo {
                    velocidad: deseada.clamp_length_max(RAPIDEZ_DE_ACECHO),
                    agilidad: 2.2,
                    giro: GIRO_AL_ACECHAR,
                    mira: hacia,
                }
            }
            Estado::Aviso => Rumbo {
                velocidad: presa.velocidad * 0.6,
                agilidad: 2.5,
                giro: if self.tiempo < DURACION_DEL_AVISO - PUNTERIA_FIJA {
                    GIRO_AL_APUNTAR
                } else {
                    0.0
                },
                mira: presa.encuentro_desde(lugar, RAPIDEZ_DE_EMBESTIDA) - lugar,
            },
            Estado::Embestida => Rumbo {
                velocidad: self.rumbo * RAPIDEZ_DE_EMBESTIDA,
                agilidad: 7.0,
                giro: 0.0,
                mira: self.rumbo,
            },
            Estado::Frenado => Rumbo {
                velocidad: Vec3::ZERO,
                agilidad: 1.8,
                giro: GIRO_AL_FRENAR,
                mira: hacia,
            },
            Estado::Sobrecalentado => Rumbo {
                velocidad: Vec3::ZERO,
                agilidad: 2.2,
                giro: 0.0,
                mira: self.rumbo,
            },
        }
    }

    fn apartarse_de(&self, presa: &Presa) -> Vec3 {
        let separacion = self.postura.lugar - presa.lugar;
        let cercania = 1.0 - separacion.length() / DISTANCIA_DE_RESPETO;
        if cercania <= 0.0 {
            return Vec3::ZERO;
        }
        let rumbo = presa.velocidad.normalize_or(Vec3::NEG_Z);
        let al_lado = separacion - rumbo * separacion.dot(rumbo);
        al_lado.normalize_or(Vec3::Y) * EMPUJE_DE_RESPETO * cercania
    }

    fn puesto_de_acecho(&self, presa: &Presa) -> Vec3 {
        let rumbo = presa.marco.rumbo().with_y(0.0).normalize_or(Vec3::NEG_Z);
        let vaiven = (self.tiempo_total * RITMO_DEL_VAIVEN).sin() * VAIVEN;
        let puesto = presa.lugar + rumbo * DISTANCIA_DE_ACECHO + rumbo.cross(Vec3::Y) * vaiven;
        puesto
            .with_y(0.0)
            .clamp_length_max(INICIO_DEL_VIRAJE)
            .with_y(puesto.y)
    }
}
