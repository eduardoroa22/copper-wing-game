mod bagre;
mod caudal;
mod espuma;
mod laguna;
mod obras;
mod orilla;
mod parcelas;
mod postes;
#[cfg(test)]
mod pruebas;
mod rasante;
mod vista;

pub use self::vista::componer_el_arrozal;

use glam::{Vec2, Vec3};

use self::bagre::Bagre;
use self::caudal::Caudal;
use self::espuma::Espuma;
use self::laguna::Laguna;
use self::orilla::Orilla;
use self::postes::Postes;
use self::rasante::{Contacto, cercania_al_agua, contacto_con_el_agua};
use super::esclusas::Esclusas;
use super::nave::Nave;
use super::sucesos::Suceso;
use crate::motor::Agua;

pub const NIVEL_DEL_AGUA: f32 = -22.0;
pub const ALTURA_DE_FLOTACION: f32 = 1.3;
const IMPULSO_DEL_SALTO: f32 = 12.0;
const PAUSA_ENTRE_SALPICADURAS: f32 = 0.9;
const PAUSA_ENTRE_TIROS: f32 = 0.4;
const RITMO_DE_LA_CALMA: f32 = 1.4;
const ROCE_EN_CALMA: f32 = 0.75;
const ENFRIAMIENTO_EXTRA: f32 = 2.2;
const CERCANIA_PARA_AVISAR: f32 = 0.5;
const SALPICADURA_DEL_SALTO: usize = 10;
const SALPICADURA_DEL_CHOQUE: usize = 34;
const SALPICADURA_DE_UN_TIRO: usize = 4;

#[derive(Default)]
pub struct Arrozal {
    tiempo: f32,
    avance: f32,
    cercania: f32,
    choque: Option<Vec3>,
    pausa: f32,
    pausa_de_los_tiros: f32,
    tiempo_a_ras: f32,
    se_hundio: bool,
    caudal: Caudal,
    espuma: Espuma,
    postes: Postes,
    orilla: Orilla,
    esclusas: Option<Esclusas>,
    bagre: Option<Bagre>,
    laguna: Option<Laguna>,
}

impl Arrozal {
    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.espuma.ajustar_densidad(densidad);
    }

    pub fn actualizar(
        &mut self,
        nave: &mut Nave,
        velocidad_de_avance: f32,
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        self.tiempo += delta;
        self.avance += velocidad_de_avance * delta;
        self.pausa = (self.pausa - delta).max(0.0);
        self.pausa_de_los_tiros = (self.pausa_de_los_tiros - delta).max(0.0);
        self.mover_el_caudal(velocidad_de_avance, delta);
        let hay_campo = self.orilla.sigue_el_campo();
        let rozado = self
            .postes
            .actualizar(nave.posicion(), velocidad_de_avance, delta, hay_campo);
        if rozado && !nave.esta_derribada() {
            sucesos.push(Suceso::RoceHeroico);
        }
        self.tocar_el_agua(nave, sucesos);
        let antes = self.cercania;
        self.cercania = if nave.esta_derribada() {
            0.0
        } else {
            cercania_al_agua(nave.posicion().y - self.nivel())
        };
        self.tiempo_a_ras = if self.cercania > 0.0 {
            self.tiempo_a_ras + delta
        } else {
            0.0
        };
        if antes < CERCANIA_PARA_AVISAR && self.cercania >= CERCANIA_PARA_AVISAR {
            sucesos.push(Suceso::AguaRozada);
        }
        self.espuma.levantar(nave.posicion(), self.cercania, delta);
    }

    fn tocar_el_agua(&mut self, nave: &mut Nave, sucesos: &mut Vec<Suceso>) {
        let altura = nave.posicion().y - self.nivel();
        if nave.esta_derribada() {
            if altura < 0.0 && !self.se_hundio {
                self.se_hundio = true;
                self.salpicar(nave.posicion().extend(0.0), SALPICADURA_DEL_CHOQUE);
                sucesos.push(Suceso::NaveHundida);
            }
            return;
        }
        let (gotas, suceso) = match contacto_con_el_agua(altura, nave.velocidad().y) {
            Contacto::Ninguno => return,
            Contacto::Salto => (SALPICADURA_DEL_SALTO, Suceso::AguaGolpeada),
            Contacto::Choque => {
                self.choque = Some(Vec3::Y);
                (SALPICADURA_DEL_CHOQUE, Suceso::AguaEmbestida)
            }
        };
        nave.rebotar_hacia_arriba(self.nivel() + ALTURA_DE_FLOTACION, IMPULSO_DEL_SALTO);
        if self.pausa <= 0.0 || suceso == Suceso::AguaEmbestida {
            self.pausa = PAUSA_ENTRE_SALPICADURAS;
            self.salpicar(nave.posicion().extend(0.0), gotas);
            sucesos.push(suceso);
        }
    }

    pub fn salpicar(&mut self, lugar: Vec3, gotas: usize) {
        self.espuma.salpicar(lugar.with_y(self.nivel()), gotas);
    }

    pub fn tragar_el_tiro(&mut self, punto: Vec3) -> bool {
        let entra = punto.y <= self.nivel();
        if entra {
            self.salpicar(punto, SALPICADURA_DE_UN_TIRO);
        }
        entra || self.esclusas().is_some_and(|una| una.detiene(punto))
    }

    pub fn tomar_el_choque(&mut self, nave: Vec2, radio: f32) -> Option<Vec3> {
        self.choque
            .take()
            .or_else(|| self.postes.chocar_con(nave, radio))
            .or_else(|| self.esclusas.as_mut()?.chocar_con(nave, radio))
    }

    pub fn anunciar_el_tiro(&mut self) -> bool {
        let suena = self.pausa_de_los_tiros <= 0.0;
        if suena {
            self.pausa_de_los_tiros = PAUSA_ENTRE_TIROS;
        }
        suena
    }

    pub fn fuerza_del_roce(&self) -> f32 {
        let novedad = (-self.tiempo_a_ras * RITMO_DE_LA_CALMA).exp();
        self.cercania * (ROCE_EN_CALMA + (1.0 - ROCE_EN_CALMA) * novedad)
    }

    pub fn factor_de_enfriamiento(&self) -> f32 {
        1.0 + ENFRIAMIENTO_EXTRA * self.cercania
    }

    pub fn agua(&self) -> Agua {
        Agua {
            nivel: self.nivel(),
            tiempo: self.tiempo,
            avance: self.avance,
        }
    }
}
