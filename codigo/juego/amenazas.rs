mod consultas;
mod numeros;

use glam::{Vec2, Vec3};

use super::cosechadora::{Cosechadora, Etapa};
use super::cultivos::{Cultivos, Siembra};
use super::enjambre::{Acoso, Enjambre};
use super::flota::{Flota, Maniobras};
use super::fumigadores::Fumigadores;
use super::sucesos::Suceso;
use super::trampa::atrapa;
use super::trillador::Trillador;

pub use numeros::Numero;

const VIDA_DEL_TRILLADOR: u32 = 95;
const SEGADORES_POR_SUELTA: usize = 3;

pub struct Baja {
    pub lugar: Vec3,
    pub suceso: Suceso,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Blanco {
    pub centro: Vec3,
    pub velocidad: Vec3,
    pub radio: f32,
}

pub struct Amenazas {
    enjambre: Enjambre,
    flota: Flota,
    jefe: Option<Trillador>,
    cosechadora: Cosechadora,
    cultivos: Cultivos,
    fumigadores: Fumigadores,
    hay_siembra: bool,
    hay_fumigadores: bool,
    avance: f32,
    armadas: bool,
}

impl Amenazas {
    pub fn nuevas() -> Self {
        Self {
            enjambre: Enjambre::nuevo(),
            flota: Flota::nueva(),
            jefe: None,
            cosechadora: Cosechadora::nueva(),
            cultivos: Cultivos::nuevos(),
            fumigadores: Fumigadores::nuevos(),
            hay_siembra: false,
            hay_fumigadores: false,
            avance: 0.0,
            armadas: true,
        }
    }

    pub fn disponer(&mut self, hay_siembra: bool, hay_fumigadores: bool) {
        self.hay_siembra = hay_siembra;
        self.hay_fumigadores = hay_fumigadores;
    }

    pub fn convocar_trillador(&mut self, objetivo: Vec2, sucesos: &mut Vec<Suceso>) {
        if self.jefe.is_none() {
            self.jefe = Some(Trillador::nuevo(VIDA_DEL_TRILLADOR, objetivo));
            sucesos.push(Suceso::JefeAparece);
        }
    }

    pub fn convocar_cosechadora(&mut self, sucesos: &mut Vec<Suceso>) {
        if self.cosechadora.etapa() == Etapa::Lejana {
            self.cosechadora.convocar(0);
            sucesos.push(Suceso::CosechadoraLlega);
        }
    }

    pub fn abrir_la_boca(&mut self) {
        self.cosechadora.convocar(0);
        self.cosechadora.abrir_la_boca();
    }

    pub fn tragar_a_cobre(&mut self) {
        self.enjambre = Enjambre::nuevo();
        self.fumigadores = Fumigadores::nuevos();
        self.flota.vaciar();
        self.cosechadora.tragar();
    }

    pub fn retirar_la_cosechadora(&mut self) {
        self.cosechadora.retirarse();
    }

    pub fn actualizar(&mut self, delta: f32, mut acoso: Acoso, sucesos: &mut Vec<Suceso>) {
        let objetivo = acoso.objetivo;
        let trampa = acoso.trampa;
        self.avance = acoso.velocidad_de_avance;
        self.cosechadora
            .actualizar(delta, objetivo, &mut *acoso.disparos);
        let siembra = Siembra {
            velocidad_de_avance: acoso.velocidad_de_avance,
            hay_siembra: self.hay_siembra,
            estan_armados: !acoso.hay_tregua,
            objetivo,
            disparos: &mut *acoso.disparos,
            trampa,
        };
        self.cultivos.actualizar(delta, siembra);
        let llegan_fumigadores = self.hay_fumigadores && self.jefe.is_none();
        self.fumigadores.actualizar(
            delta,
            acoso.velocidad_de_avance,
            llegan_fumigadores,
            trampa,
            sucesos,
        );
        self.armadas = !acoso.hay_tregua;
        let mut sueltas = Vec::new();
        self.flota.actualizar(Maniobras {
            delta,
            avance: acoso.velocidad_de_avance,
            objetivo,
            disparos: &mut *acoso.disparos,
            trampa,
            sueltas: &mut sueltas,
            sucesos,
        });
        for suelta in sueltas {
            self.enjambre
                .soltar(suelta, objetivo, SEGADORES_POR_SUELTA, self.armadas);
        }
        acoso.hay_tregua =
            acoso.hay_tregua || self.jefe.is_some() || self.cosechadora_pide_tregua();
        self.enjambre.actualizar(delta, acoso);
        if let Some(jefe) = &mut self.jefe {
            jefe.apagar_destello(delta);
            let esta_atrapado = atrapa(trampa, jefe.posicion());
            if !esta_atrapado && jefe.actualizar(delta, objetivo) {
                sucesos.push(Suceso::JefeEmbiste);
            }
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if let Some(lugar) = self.enjambre.derribar_en(punto, radio) {
            return Some(Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
            });
        }
        let impacto_en_el_jefe = self
            .jefe
            .as_mut()
            .and_then(|jefe| jefe.recibir_disparo(punto, radio));
        if let Some(impacto) = impacto_en_el_jefe {
            let suceso = if impacto.fue_destruido {
                self.jefe = None;
                Suceso::JefeDerribado
            } else {
                Suceso::ImpactoEnJefe
            };
            return Some(Baja {
                lugar: impacto.lugar,
                suceso,
            });
        }
        self.flota
            .recibir_disparo(punto, radio)
            .or_else(|| self.cultivos.recibir_disparo(punto, radio))
            .or_else(|| self.fumigadores.recibir_disparo(punto, radio))
            .or_else(|| self.cosechadora.recibir_disparo(punto, radio))
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        if let Some(segador) = self.enjambre.embestir(lugar, radio) {
            return Some(segador);
        }
        let jefe = self
            .jefe
            .as_ref()
            .filter(|jefe| jefe.toca(lugar, radio))
            .map(Trillador::posicion);
        jefe.or_else(|| self.flota.embestir(lugar, radio))
            .or_else(|| self.cultivos.choca_con(lugar, radio))
            .or_else(|| self.fumigadores.choca_con(lugar, radio))
    }

    fn cosechadora_pide_tregua(&self) -> bool {
        !matches!(
            self.cosechadora.etapa(),
            Etapa::Lejana | Etapa::Compuertas | Etapa::Interior
        )
    }
}
