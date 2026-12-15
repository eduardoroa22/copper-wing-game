mod consultas;
mod numeros;

use glam::Vec3;

use super::cosechadora::{Cosechadora, Etapa};
use super::cultivos::{Cultivos, Siembra};
use super::enjambre::{Acoso, Enjambre};
use super::flota::{Flota, Maniobras};
use super::fumigadores::Fumigadores;
use super::sucesos::Suceso;

pub use numeros::Numero;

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

    pub fn despejar(&mut self) {
        self.enjambre = Enjambre::nuevo();
        self.fumigadores = Fumigadores::nuevos();
        self.cultivos = Cultivos::nuevos();
        self.flota.vaciar();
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
        self.fumigadores.actualizar(
            delta,
            acoso.velocidad_de_avance,
            self.hay_fumigadores,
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
        acoso.hay_tregua = acoso.hay_tregua || self.cosechadora_pide_tregua();
        self.enjambre.actualizar(delta, acoso);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if let Some(lugar) = self.enjambre.derribar_en(punto, radio) {
            return Some(Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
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
        self.flota
            .embestir(lugar, radio)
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
