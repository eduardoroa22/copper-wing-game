use glam::Vec3;

use super::Simulacion;
use super::combate::repartir_la_baja;
use crate::juego::minas::RADIO_DEL_ESTALLIDO_DE_MINA;
use crate::juego::sucesos::Suceso;

pub const RADIO_DEL_ESTALLIDO: f32 = 10.0;
const GOLPES_A_LOS_SILOS: usize = 8;
const GOLPES_A_BLANCOS_FIRMES: u32 = 4;
const TOPE_DE_BAJAS: u32 = 14;
const COSECHA_MINIMA: u32 = 2;
const GRAN_COSECHA: u32 = 3;

impl Simulacion {
    pub(super) fn resolver_las_minas(&mut self) {
        for centro in self.amenazas.estallidos_de_minas() {
            self.sucesos.push(Suceso::MinaEstalla);
            self.efectos.estallar_por(Suceso::MinaEstalla, centro);
            for _ in 0..GOLPES_A_LOS_SILOS {
                let silo = self
                    .silos
                    .recibir_disparo(centro, RADIO_DEL_ESTALLIDO_DE_MINA);
                let Some(impacto) = silo else {
                    break;
                };
                if impacto.fue_destruido {
                    self.anotar_la_baja(Suceso::SiloRoto, impacto.lugar);
                }
            }
            self.repartir_el_estallido(centro, RADIO_DEL_ESTALLIDO_DE_MINA);
        }
    }

    pub(super) fn resolver_tiros_cargados(&mut self) {
        let blancos = self.blancos_a_tiro();
        let estallidos = self.arsenal.tiros_cargados_mut().reventar(&blancos);
        for centro in estallidos {
            self.estallar_la_carga(centro);
        }
    }

    fn estallar_la_carga(&mut self, centro: Vec3) {
        self.efectos.estallar_la_carga(centro);
        self.sucesos.push(Suceso::EstallidoCargado);
        let mut acierta = self.repartir_el_estallido(centro, RADIO_DEL_ESTALLIDO);
        if let Some(impacto) = self.silos.recibir_disparo(centro, RADIO_DEL_ESTALLIDO) {
            acierta = true;
            let suceso = if impacto.fue_destruido {
                Suceso::SiloRoto
            } else {
                Suceso::ImpactoEnSilo
            };
            self.anotar_la_baja(suceso, impacto.lugar);
        }
        if acierta {
            self.estadisticas.acertar();
        }
    }

    fn repartir_el_estallido(&mut self, centro: Vec3, radio: f32) -> bool {
        let mut derribos = 0;
        let mut firmes = 0;
        let mut acierta = false;
        for _ in 0..TOPE_DE_BAJAS {
            let baja = self
                .incursion
                .recibir_disparo(centro, radio)
                .or_else(|| self.rescate.recibir_disparo(centro, radio))
                .or_else(|| self.amenazas.recibir_disparo(centro, radio))
                .or_else(|| self.arena.as_mut()?.recibir_disparo(centro, radio));
            let Some(baja) = baja else {
                break;
            };
            if baja.suceso == Suceso::TiroEnTierra {
                break;
            }
            acierta = true;
            self.anotar_la_baja(baja.suceso, baja.lugar);
            if baja.suceso.es_derribo() {
                derribos += 1;
            } else {
                firmes += 1;
                if firmes >= GOLPES_A_BLANCOS_FIRMES {
                    break;
                }
            }
        }
        if derribos >= COSECHA_MINIMA {
            self.sucesos.push(Suceso::Cosecha(derribos));
            self.efectos.anunciar_cosecha(centro, derribos);
        }
        if derribos >= GRAN_COSECHA {
            self.sucesos.push(Suceso::GranCosecha);
        }
        acierta
    }

    fn anotar_la_baja(&mut self, suceso: Suceso, lugar: Vec3) {
        repartir_la_baja(suceso, lugar, &mut self.recolectables, &mut self.efectos);
        self.sucesos.push(suceso);
    }
}
