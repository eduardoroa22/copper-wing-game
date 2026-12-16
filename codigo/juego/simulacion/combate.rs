use glam::Vec3;

use super::Simulacion;
use crate::juego::amenazas::Blanco;
use crate::juego::arsenal::RADIO_DEL_LASER;
use crate::juego::bitacora::Origen;
use crate::juego::efectos::Efectos;
use crate::juego::nave::RADIO_DE_CHOQUE;
use crate::juego::recolectables::Recolectables;
use crate::juego::sucesos::Suceso;

const SEMILLAS_POR_FUMIGADOR: usize = 2;
const SEMILLAS_POR_TOLVA: usize = 6;
const SEMILLAS_POR_EMPACADORA: usize = 2;
const SEMILLAS_POR_TRASPLANTADORA: usize = 5;
const SEMILLAS_POR_ACHICADORA: usize = 4;
const SEMILLAS_POR_ESCLUSA: usize = 2;
const ALTURA_MINIMA_SOBRE_EL_AGUA: f32 = -12.0;
const ALTURA_DE_LAS_SEMILLAS: f32 = 12.0;

impl Simulacion {
    pub fn blancos_a_tiro(&self) -> Vec<Blanco> {
        let mut blancos = self.amenazas.blancos();
        blancos.extend(self.incursion.blancos());
        blancos.extend(self.rescate.blancos());
        if let Some(arena) = &self.arena {
            blancos.extend(arena.blancos());
        }
        blancos.extend(self.blancos_del_agua());
        blancos.extend(self.blancos_de_la_drenadora());
        blancos
    }

    pub(super) fn resolver_laseres(&mut self) {
        let revienta = self.arsenal.equipo().canion().revienta();
        let mut remaches: Vec<Vec3> = Vec::new();
        let mut del_agua: Vec<(Suceso, Vec3)> = Vec::new();
        let Self {
            arsenal,
            amenazas,
            incursion,
            arena,
            arrozal,
            drenadora,
            rescate,
            silos,
            efectos,
            recolectables,
            sucesos,
            estadisticas,
            ..
        } = self;
        arsenal.laseres().retirar_si(|punto| {
            let impacto = incursion
                .recibir_disparo(punto, RADIO_DEL_LASER)
                .or_else(|| rescate.recibir_disparo(punto, RADIO_DEL_LASER))
                .or_else(|| amenazas.recibir_disparo(punto, RADIO_DEL_LASER))
                .or_else(|| arena.as_mut()?.recibir_disparo(punto, RADIO_DEL_LASER))
                .or_else(|| arrozal.as_mut()?.recibir_disparo(punto, RADIO_DEL_LASER))
                .or_else(|| drenadora.as_mut()?.recibir_disparo(punto, RADIO_DEL_LASER))
                .map(|baja| (baja.suceso, baja.lugar))
                .or_else(|| {
                    let impacto = silos.recibir_disparo(punto, RADIO_DEL_LASER)?;
                    let suceso = if impacto.fue_destruido {
                        Suceso::SiloRoto
                    } else {
                        Suceso::ImpactoEnSilo
                    };
                    Some((suceso, impacto.lugar))
                });
            let Some((suceso, lugar)) = impacto else {
                return false;
            };
            repartir_la_baja(suceso, lugar, recolectables, efectos);
            if suceso != Suceso::TiroEnTierra {
                estadisticas.acertar();
            }
            sucesos.push(suceso);
            del_agua.push((suceso, lugar));
            if revienta {
                remaches.push(lugar);
            }
            true
        });
        self.reventar_remaches(remaches);
        for (suceso, lugar) in del_agua {
            self.salpicar_la_baja(suceso, lugar);
        }
    }

    pub(super) fn resolver_golpes_a_la_nave(&mut self) {
        if self.nave.esta_derribada() || self.nivel.esta_terminado() {
            return;
        }
        let lugar = self.nave.posicion().extend(0.0);
        self.recolectables.recoger(lugar, &mut self.sucesos);
        if self.incursion.protege_a_la_nave() {
            return;
        }
        let mut golpes: Vec<(Vec3, Origen)> = Vec::new();
        if let Some(alejamiento) = self.silos.chocar_con(lugar, RADIO_DE_CHOQUE) {
            golpes.push((alejamiento, Origen::Silo));
        }
        if let Some(origen) = self.amenazas.embestir(lugar, RADIO_DE_CHOQUE) {
            golpes.push((lugar - origen, Origen::Embestida));
        }
        if let Some(arena) = &mut self.arena {
            if let Some(alejamiento) = arena.chocar_con_un_silo(lugar, RADIO_DE_CHOQUE) {
                golpes.push((alejamiento, Origen::Silo));
            }
            if let Some(alejamiento) = arena.tomar_el_choque() {
                golpes.push((alejamiento, Origen::Silo));
            }
            if let Some(origen) = arena.embestir(lugar, RADIO_DE_CHOQUE) {
                golpes.push((lugar - origen, Origen::Embestida));
            }
        }
        if let Some(arrozal) = &mut self.arrozal
            && let Some(alejamiento) =
                arrozal.tomar_el_choque(self.nave.posicion(), RADIO_DE_CHOQUE)
        {
            golpes.push((alejamiento, Origen::Agua));
        }
        if let Some(alejamiento) = self.choque_con_la_drenadora() {
            golpes.push((alejamiento, Origen::Embestida));
        }
        if let Some(choque) = self.incursion.evaluar_choque(lugar, RADIO_DE_CHOQUE)
            && !choque.es_roce
        {
            golpes.push((choque.alejamiento.extend(0.0), Origen::ObstaculoInterior));
        }
        self.tiros_enemigos.retirar_si(|punto| {
            let acierta = punto.distance(lugar) <= RADIO_DE_CHOQUE;
            if acierta {
                golpes.push((lugar - punto, Origen::Tiro));
            }
            acierta
        });
        for (alejamiento, origen) in golpes {
            if self.nave.recibir_golpe(alejamiento.truncate()) {
                self.bitacora.anotar(origen);
                if let (Origen::Embestida, Some(arena)) = (origen, &mut self.arena) {
                    arena.anotar_embestida_acertada();
                }
                self.persecucion.sacudir(1.0);
                self.efectos.golpear_a_la_nave(lugar);
                self.sucesos.push(if self.nave.esta_derribada() {
                    Suceso::NaveDerribada
                } else {
                    Suceso::GolpeALaNave
                });
            }
        }
    }
}

fn sobre_el_agua(lugar: Vec3) -> Vec3 {
    lugar.with_y(lugar.y.max(ALTURA_MINIMA_SOBRE_EL_AGUA))
}

pub(super) fn repartir_la_baja(
    suceso: Suceso,
    lugar: Vec3,
    recolectables: &mut Recolectables,
    efectos: &mut Efectos,
) {
    match suceso {
        Suceso::SiloRoto => recolectables.soltar_semillas(lugar),
        Suceso::FumigadorDerribadoATiempo => recolectables.soltar(lugar, SEMILLAS_POR_FUMIGADOR),
        Suceso::TrasplantadoraDerribada => {
            recolectables.soltar(sobre_el_agua(lugar), SEMILLAS_POR_TRASPLANTADORA)
        }
        Suceso::AchicadoraRota => {
            recolectables.soltar(sobre_el_agua(lugar), SEMILLAS_POR_ACHICADORA)
        }
        Suceso::EsclusaAbierta => recolectables.soltar(lugar, SEMILLAS_POR_ESCLUSA),
        Suceso::EmpacadoraDerribada => recolectables.soltar(lugar, SEMILLAS_POR_EMPACADORA),
        Suceso::TolvaDerribada => {
            let lugar = lugar.with_y(lugar.y.min(ALTURA_DE_LAS_SEMILLAS));
            recolectables.soltar(lugar, SEMILLAS_POR_TOLVA)
        }
        _ => {}
    }
    efectos.estallar_por(suceso, lugar);
}
