use glam::Vec3;

use super::casco::{
    COMPUERTAS, EJES, OJOS, RADIO_DE_LA_COMPUERTA, RADIO_DEL_EJE, RADIO_DEL_OJO, Trago, al_mundo,
    toca_el_casco,
};
use crate::juego::arena::cazadores::Cazadores;
use crate::juego::arena::presa::Presa;
use crate::juego::sucesos::Suceso;
use crate::utilidades::Azar;

const VIDA_DEL_OJO: u32 = 10;
const VIDA_DE_LA_COMPUERTA: u32 = 12;
const VIDA_DEL_EJE: u32 = 16;
pub(super) const AVISO_DEL_HAZ: f32 = 1.1;
pub(super) const DESCANSO_DEL_OJO: f32 = 3.5;
const PRIMERA_SUELTA: f32 = 3.0;
pub(super) const ESPERA_DEL_TAMBOR: f32 = 2.2;
pub(super) const DESCANSO_DEL_FRENO: f32 = 3.0;
const DANIO_CON_EL_TAMBOR_FRENADO: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase {
    Defensas,
    Tambor,
    Trabada,
}

#[derive(Clone, Copy)]
pub(super) struct Mira {
    pub ojo: usize,
    pub hacia: Vec3,
    pub tiempo: f32,
    pub(super) lanzados: u32,
}

pub struct Nodriza {
    pub(super) fase: Fase,
    pub(super) tiempo: f32,
    pub(super) vida_de_ojos: [u32; 2],
    pub(super) vida_de_compuertas: [u32; 2],
    pub(super) vida_de_ejes: [u32; 2],
    pub(super) mira: Option<Mira>,
    pub(super) giro_del_tambor: f32,
    pub(super) freno: f32,
    pub(super) trago: Option<Trago>,
    pub(super) espera_del_ojo: f32,
    pub(super) proximo_ojo: usize,
    pub(super) espera_de_compuertas: f32,
    pub(super) proxima_compuerta: usize,
    pub(super) espera_del_tambor: f32,
}

pub struct Debil {
    pub lugar: Vec3,
    pub radio: f32,
}

impl Default for Nodriza {
    fn default() -> Self {
        Self {
            fase: Fase::Defensas,
            tiempo: 0.0,
            vida_de_ojos: [VIDA_DEL_OJO; 2],
            vida_de_compuertas: [VIDA_DE_LA_COMPUERTA; 2],
            vida_de_ejes: [VIDA_DEL_EJE; 2],
            mira: None,
            giro_del_tambor: 0.0,
            freno: -DESCANSO_DEL_FRENO,
            trago: None,
            espera_del_ojo: DESCANSO_DEL_OJO,
            proximo_ojo: 0,
            espera_de_compuertas: PRIMERA_SUELTA,
            proxima_compuerta: 0,
            espera_del_tambor: ESPERA_DEL_TAMBOR,
        }
    }
}

impl Nodriza {
    pub fn con_el_tambor_al_descubierto() -> Self {
        Self {
            fase: Fase::Tambor,
            vida_de_ojos: [0; 2],
            vida_de_compuertas: [0; 2],
            ..Self::default()
        }
    }

    pub fn con_la_boca_abierta() -> Self {
        Self {
            fase: Fase::Trabada,
            vida_de_ojos: [0; 2],
            vida_de_compuertas: [0; 2],
            vida_de_ejes: [0; 2],
            ..Self::default()
        }
    }

    pub fn actualizar(
        &mut self,
        presa: &mut Presa,
        cazadores: &mut Cazadores,
        azar: &mut Azar,
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        self.tiempo += delta;
        match self.fase {
            Fase::Defensas => {
                self.mirar_con_los_ojos(presa, delta, sucesos);
                self.soltar_segadores(presa, cazadores, azar, delta);
            }
            Fase::Tambor => self.girar_el_tambor(presa, delta, sucesos),
            Fase::Trabada => {
                let trago = self
                    .trago
                    .get_or_insert_with(|| Trago::desde_el(presa.marco));
                trago.tiempo += delta;
            }
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Suceso> {
        if self.fase == Fase::Trabada {
            return None;
        }
        let danio = if self.freno > 0.0 {
            DANIO_CON_EL_TAMBOR_FRENADO
        } else {
            1
        };
        let tocado = self.vidas().into_iter().find(|(lugar, alcance, vida)| {
            **vida > 0 && al_mundo(*lugar).distance(punto) <= alcance + radio
        });
        let Some((_, _, vida)) = tocado else {
            return toca_el_casco(punto, radio).then_some(Suceso::CascoBlindado);
        };
        *vida = vida.saturating_sub(danio);
        if *vida > 0 {
            return Some(Suceso::ImpactoEnJefe);
        }
        Some(self.avanzar_de_fase())
    }

    pub fn choca(&self, punto: Vec3, radio: f32) -> bool {
        self.trago.is_none() && toca_el_casco(punto, radio)
    }

    pub fn puntos_debiles(&self) -> Vec<Debil> {
        let vivos = |lugares: [Vec3; 2], vidas: [u32; 2], radio: f32| {
            lugares
                .into_iter()
                .zip(vidas)
                .filter(|(_, vida)| *vida > 0)
                .map(move |(lugar, _)| Debil {
                    lugar: al_mundo(lugar),
                    radio,
                })
        };
        match self.fase {
            Fase::Defensas => vivos(OJOS, self.vida_de_ojos, RADIO_DEL_OJO)
                .chain(vivos(
                    COMPUERTAS,
                    self.vida_de_compuertas,
                    RADIO_DE_LA_COMPUERTA,
                ))
                .collect(),
            Fase::Tambor => vivos(EJES, self.vida_de_ejes, RADIO_DEL_EJE).collect(),
            Fase::Trabada => Vec::new(),
        }
    }

    pub fn vida_restante(&self) -> f32 {
        if self.fase == Fase::Trabada {
            return 0.0;
        }
        let total = 2 * (VIDA_DEL_OJO + VIDA_DE_LA_COMPUERTA + VIDA_DEL_EJE);
        let queda: u32 = [
            self.vida_de_ojos,
            self.vida_de_compuertas,
            self.vida_de_ejes,
        ]
        .iter()
        .flatten()
        .sum();
        queda as f32 / total as f32
    }

    pub fn abrio_la_boca(&self) -> bool {
        self.fase == Fase::Trabada
    }

    #[cfg(test)]
    pub fn fase(&self) -> Fase {
        self.fase
    }

    fn vidas(&mut self) -> Vec<(Vec3, f32, &mut u32)> {
        let con = |lugares: [Vec3; 2], radio: f32| lugares.map(|lugar| (lugar, radio));
        match self.fase {
            Fase::Defensas => con(OJOS, RADIO_DEL_OJO)
                .into_iter()
                .chain(con(COMPUERTAS, RADIO_DE_LA_COMPUERTA))
                .zip(
                    self.vida_de_ojos
                        .iter_mut()
                        .chain(&mut self.vida_de_compuertas),
                )
                .map(|((lugar, radio), vida)| (lugar, radio, vida))
                .collect(),
            _ => con(EJES, RADIO_DEL_EJE)
                .into_iter()
                .zip(&mut self.vida_de_ejes)
                .map(|((lugar, radio), vida)| (lugar, radio, vida))
                .collect(),
        }
    }

    fn avanzar_de_fase(&mut self) -> Suceso {
        let quedan = |vidas: &[u32]| vidas.iter().any(|vida| *vida > 0);
        match self.fase {
            Fase::Defensas if !quedan(&self.vida_de_ojos) && !quedan(&self.vida_de_compuertas) => {
                self.fase = Fase::Tambor;
                self.mira = None;
                Suceso::TamborAlDescubierto
            }
            Fase::Tambor if !quedan(&self.vida_de_ejes) => {
                self.fase = Fase::Trabada;
                Suceso::PuntoDebilRoto
            }
            _ => Suceso::PuntoDebilRoto,
        }
    }
}
