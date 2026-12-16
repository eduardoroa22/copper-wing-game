use glam::{Vec2, Vec3};

use super::deposito::{VIDA_DE_UN_VISOR, Valvula};
use super::mangueras::{RADIO_DE_LA_BOCA, VIDA_DE_UNA_MANGUERA};
use super::medidas::{RADIO_DE_LA_VALVULA, RADIO_DEL_VISOR, VALVULA, VISORES};
use super::patas::{RADIO_DE_LA_RODILLA, VIDA_DE_UNA_RODILLA};
use super::{AGUA_A_MEDIAS, AGUA_LLENA, AGUA_SECA, Drenadora, Fase};
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::sucesos::Suceso;

const LEJANIA_MINIMA_DE_UN_BLANCO: f32 = -14.0;
const RETRASO_DEL_AGUA_AL_VOLVER: f32 = 0.7;
const PRISA_DE_LA_OLA: f32 = 2.6;

impl Drenadora {
    #[cfg(test)]
    pub fn fase(&self) -> Fase {
        self.fase
    }

    pub fn fase_para_repetir(&self) -> Fase {
        match self.fase {
            Fase::Llegada | Fase::Mangueras => Fase::Llegada,
            Fase::SeLevanta | Fase::Patas => Fase::SeLevanta,
            _ => Fase::Caida,
        }
    }

    pub fn metros_bebidos(&self) -> f32 {
        match self.fase {
            Fase::Llegada | Fase::Mangueras => AGUA_LLENA,
            Fase::SeLevanta | Fase::Patas => AGUA_A_MEDIAS,
            Fase::Caida | Fase::Deposito | Fase::Reventon => AGUA_SECA,
            Fase::Ola if self.reloj < RETRASO_DEL_AGUA_AL_VOLVER => AGUA_SECA,
            Fase::Ola | Fase::Vencida => AGUA_LLENA,
        }
    }

    pub fn prisa_del_agua(&self) -> f32 {
        if matches!(self.fase, Fase::Ola | Fase::Vencida) {
            PRISA_DE_LA_OLA
        } else {
            1.0
        }
    }

    pub fn vida(&self) -> f32 {
        let del_todo =
            (VIDA_DE_UNA_MANGUERA * 3 + VIDA_DE_UNA_RODILLA * 4 + VIDA_DE_UN_VISOR * 3) as f32;
        let mangueras = if self.fase < Fase::SeLevanta {
            self.mangueras.vida()
        } else {
            0
        };
        let patas = if self.fase < Fase::Caida {
            self.patas.vida()
        } else {
            0
        };
        match self.fase {
            Fase::Llegada => (self.reloj / super::LLEGADA).min(1.0),
            Fase::Ola | Fase::Vencida => 0.0,
            _ => (mangueras + patas + self.deposito.vida()) as f32 / del_todo,
        }
    }

    pub fn pide_una_bomba(&self) -> bool {
        self.fase == Fase::Deposito && self.deposito.valvula == Valvula::Abierta
    }

    pub fn blancos(&self) -> Vec<Blanco> {
        let blanco = |centro: Vec3, radio: f32| Blanco {
            centro,
            velocidad: Vec3::ZERO,
            radio,
        };
        let mut blancos: Vec<Blanco> = match self.fase {
            Fase::Mangueras => self
                .mangueras
                .lista
                .iter()
                .filter(|manguera| !manguera.esta_rota())
                .map(|manguera| blanco(manguera.cabeza, RADIO_DE_LA_BOCA))
                .collect(),
            Fase::Patas => self
                .patas
                .lista
                .iter()
                .filter(|pata| !pata.esta_rota())
                .map(|pata| blanco(pata.huesos(&self.postura).rodilla, RADIO_DE_LA_RODILLA))
                .collect(),
            Fase::Deposito if self.deposito.valvula == Valvula::Trabada => VISORES
                .iter()
                .zip(self.deposito.visores)
                .filter(|(_, vida)| *vida > 0)
                .map(|(visor, _)| blanco(self.postura.punto(*visor), RADIO_DEL_VISOR))
                .collect(),
            Fase::Deposito => vec![blanco(self.postura.punto(VALVULA), RADIO_DE_LA_VALVULA)],
            _ => Vec::new(),
        };
        blancos.retain(|blanco| blanco.centro.z < LEJANIA_MINIMA_DE_UN_BLANCO);
        blancos
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let herida = match self.fase {
            Fase::Mangueras => self
                .mangueras
                .recibir_disparo(punto, radio)
                .map(|(lugar, rota)| (lugar, rota, Suceso::MangueraRota)),
            Fase::Patas => self
                .patas
                .recibir_disparo(&self.postura, punto, radio)
                .map(|(lugar, rota)| (lugar, rota, Suceso::RodillaRota)),
            Fase::Deposito => self
                .deposito
                .recibir_disparo(&self.postura, punto, radio)
                .map(|(lugar, roto)| (lugar, roto, Suceso::VisorRoto)),
            _ => None,
        };
        if let Some((lugar, se_rompe, suceso)) = herida {
            return Some(if se_rompe {
                Baja { lugar, suceso }
            } else {
                Baja {
                    lugar: punto,
                    suceso: Suceso::ImpactoEnJefe,
                }
            });
        }
        let en_la_valvula =
            self.fase == Fase::Deposito && self.deposito.toca_la_valvula(&self.postura, punto, 0.0);
        (en_la_valvula || self.postura.blinda(punto)).then_some(Baja {
            lugar: punto,
            suceso: Suceso::CascoBlindado,
        })
    }

    pub fn chocar_con(&mut self, nave: Vec2, radio: f32, nivel: f32) -> Option<Vec3> {
        let lugar = nave.extend(0.0);
        if let Some(empuje) = self.olas.chocar_con(nave, nivel) {
            return Some(empuje);
        }
        match self.fase {
            Fase::Mangueras => self.mangueras.chocar_con(nave, radio),
            Fase::Patas if self.postura.aplasta(lugar, radio) => Some(Vec3::NEG_Y),
            Fase::Patas => self.patas.chocar_con(&self.postura, lugar, radio),
            _ => None,
        }
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        (self.fase == Fase::Patas && self.paseo.avisa_por_detras()).then_some(self.postura.lugar)
    }

    #[cfg(test)]
    pub fn rumbo_seguro(&self, nave: Vec2, nivel: f32) -> Vec2 {
        use super::olas::ALTURA_DE_LA_PISADA;
        let mut empuje = Vec2::ZERO;
        if let Some(altura) = self.mangueras.altura_del_barrido()
            && self.fase == Fase::Mangueras
        {
            let medio = nivel + altura;
            let hacia = if nave.y > medio || altura < 15.0 {
                1.0
            } else {
                -1.0
            };
            empuje.y += hacia * (1.0 - ((nave.y - medio).abs() / 11.0).min(1.0));
        }
        for ola in self.olas.iter() {
            let cresta = nivel + ola.cresta(nivel).max(ALTURA_DE_LA_PISADA) + 4.0;
            if ola.lejania > -110.0 && ola.lejania < 4.0 && nave.y < cresta {
                empuje.y += 1.0;
            }
        }
        let cerca = self.fase == Fase::Patas && self.postura.lugar.z > -140.0;
        if cerca {
            empuje.y -= ((nave.y + 2.0) / 8.0).clamp(0.0, 1.0);
            for pata in &self.patas.lista {
                let huesos = pata.huesos(&self.postura);
                let punto =
                    super::patas::cercano(huesos.rodilla, huesos.pie, nave.extend(pata.pie.z));
                let separacion = nave.x - punto.x;
                if punto.z > -95.0 && punto.z < 6.0 && separacion.abs() < 11.0 {
                    empuje.x += separacion.signum() * (1.0 - separacion.abs() / 11.0);
                }
            }
        }
        empuje * 3.0
    }
}
