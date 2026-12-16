use glam::Vec3;

use super::Simulacion;
use crate::juego::amenazas::Baja;
use crate::juego::armas::{RADIO_DEL_TIRO_DE_DRON, Reventon};
use crate::juego::explosiones::Estallido;
use crate::juego::sucesos::Suceso;

pub const RADIO_DEL_REMACHE: f32 = 4.5;
const GOLPES_DEL_REMACHE: u32 = 3;
const SILOS_POR_REMACHE: usize = 2;
const PASO_DEL_RAYO: f32 = 5.0;
const RADIO_DEL_RAYO: f32 = 1.2;
const RADIO_DEL_PINCHAZO: f32 = 0.6;

impl Simulacion {
    pub(super) fn resolver_el_armamento(&mut self, delta: f32) {
        let blancos = self.blancos_a_tiro();
        let avance = if self.vuela_en_la_arena() {
            0.0
        } else {
            self.velocidad_de_avance()
        };
        let equipo = self.arsenal.equipo_mut();
        equipo.mover_los_misiles(&blancos, avance, delta);
        for reventon in equipo.reventar(&blancos) {
            self.estallar_el_misil(&reventon);
        }
        self.resolver_los_drones();
        self.resolver_el_rayo();
    }

    pub(super) fn reventar_remaches(&mut self, impactos: Vec<Vec3>) {
        for lugar in impactos {
            self.efectos.encender(Estallido::Remache, lugar);
            self.repartir_el_estallido(lugar, RADIO_DEL_REMACHE, GOLPES_DEL_REMACHE);
            self.romper_silos(lugar, RADIO_DEL_REMACHE, SILOS_POR_REMACHE);
        }
    }

    fn estallar_el_misil(&mut self, reventon: &Reventon) {
        let ojiva = reventon.tipo.ojiva();
        self.efectos.encender(ojiva.estallido, reventon.lugar);
        self.sucesos.push(ojiva.suceso);
        self.repartir_el_estallido(reventon.lugar, ojiva.radio, ojiva.golpes);
        self.romper_silos(reventon.lugar, ojiva.radio, ojiva.golpes as usize);
    }

    fn resolver_los_drones(&mut self) {
        let mut tiros = std::mem::take(self.arsenal.equipo_mut().drones_mut().tiros_mut());
        tiros.retirar_si(|punto| {
            let Some(baja) = self.golpear(punto, RADIO_DEL_TIRO_DE_DRON) else {
                return false;
            };
            self.efectos.encender(Estallido::Bala, punto);
            self.anotar_la_baja(baja.suceso, baja.lugar);
            true
        });
        *self.arsenal.equipo_mut().drones_mut().tiros_mut() = tiros;
    }

    fn resolver_el_rayo(&mut self) {
        let Some(trayecto) = self.arsenal.equipo_mut().tomar_el_pulso() else {
            return;
        };
        let mut acierta = false;
        for blanco in self.blancos_a_tiro() {
            if !trayecto.toca(blanco.centro, blanco.radio) {
                continue;
            }
            if let Some(baja) = self.golpear(blanco.centro, RADIO_DEL_PINCHAZO) {
                acierta = true;
                self.efectos.encender(Estallido::Agua, baja.lugar);
                self.anotar_la_baja(baja.suceso, baja.lugar);
            }
        }
        let pasos = (crate::juego::armas::ALCANCE_DEL_RAYO / PASO_DEL_RAYO) as usize;
        for paso in 1..pasos {
            let punto = trayecto.origen + trayecto.rumbo * PASO_DEL_RAYO * paso as f32;
            acierta |= self.romper_silos(punto, RADIO_DEL_RAYO, 1);
        }
        if acierta {
            self.estadisticas.acertar();
        }
    }

    fn golpear(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        self.incursion
            .recibir_disparo(punto, radio)
            .or_else(|| self.rescate.recibir_disparo(punto, radio))
            .or_else(|| self.amenazas.recibir_disparo(punto, radio))
            .or_else(|| self.arena.as_mut()?.recibir_disparo(punto, radio))
            .or_else(|| self.arrozal.as_mut()?.recibir_disparo(punto, radio))
            .or_else(|| self.drenadora.as_mut()?.recibir_disparo(punto, radio))
            .filter(|baja| baja.suceso != Suceso::TiroEnTierra)
    }
}
