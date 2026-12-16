mod consultas;
mod numeros;

use glam::{Vec2, Vec3};

use super::cosechadora::Cosechadora;
use super::cultivos::{Cultivos, Siembra};
use super::enjambre::{Acoso, Enjambre};
use super::flota::{Flota, Maniobras};
use super::flotantes::{Faena, Flotantes};
use super::fumigadores::Fumigadores;
use super::minas::Minas;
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
    minas: Minas,
    flotantes: Flotantes,
    cosechadora: Cosechadora,
    cultivos: Cultivos,
    fumigadores: Fumigadores,
    hay_siembra: bool,
    hay_fumigadores: bool,
    hay_minas: bool,
    avance: f32,
    armadas: bool,
}

impl Amenazas {
    pub fn nuevas() -> Self {
        Self {
            enjambre: Enjambre::nuevo(),
            flota: Flota::nueva(),
            minas: Minas::nuevas(),
            flotantes: Flotantes::default(),
            cosechadora: Cosechadora::nueva(),
            cultivos: Cultivos::nuevos(),
            fumigadores: Fumigadores::nuevos(),
            hay_siembra: false,
            hay_fumigadores: false,
            hay_minas: false,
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
        self.minas.vaciar();
        self.flotantes.vaciar();
    }

    pub fn sembrar_minas(&mut self, hay_minas: bool) {
        self.hay_minas = hay_minas;
    }

    pub fn estallidos_de_minas(&mut self) -> Vec<Vec3> {
        self.minas.tomar_los_estallidos()
    }

    pub fn esconder_la_cosechadora(&mut self) {
        self.cosechadora.asediar();
    }

    pub fn tragar_a_cobre(&mut self) {
        self.enjambre = Enjambre::nuevo();
        self.fumigadores = Fumigadores::nuevos();
        self.flota.vaciar();
        self.minas.vaciar();
        self.cosechadora.tragar();
    }

    pub fn retirar_la_cosechadora(&mut self) {
        self.cosechadora.retirarse();
    }

    pub fn actualizar(&mut self, delta: f32, acoso: Acoso, sucesos: &mut Vec<Suceso>) {
        let objetivo = acoso.objetivo;
        let trampa = acoso.trampa;
        self.avance = acoso.velocidad_de_avance;
        self.cosechadora.actualizar(delta);
        let siembra = Siembra {
            velocidad_de_avance: acoso.velocidad_de_avance,
            hay_siembra: self.hay_siembra,
            estan_armados: !acoso.hay_tregua,
            objetivo,
            disparos: &mut *acoso.disparos,
            trampa,
        };
        self.cultivos.actualizar(delta, siembra);
        if self.cultivos.tomar_el_premio() {
            sucesos.push(Suceso::TerrazasLimpias);
        }
        self.minas
            .actualizar(delta, acoso.velocidad_de_avance, self.hay_minas, sucesos);
        self.fumigadores.actualizar(
            delta,
            acoso.velocidad_de_avance,
            self.hay_fumigadores,
            trampa,
            sucesos,
        );
        self.flotantes.actualizar(Faena {
            delta,
            avance: acoso.velocidad_de_avance,
            trampa,
            minas: &mut self.minas,
            sucesos,
        });
        self.armadas = !acoso.hay_tregua;
        let mut sueltas = Vec::new();
        self.flota.actualizar(Maniobras {
            delta,
            avance: acoso.velocidad_de_avance,
            objetivo,
            trampa,
            sueltas: &mut sueltas,
            sucesos,
        });
        for suelta in sueltas {
            self.enjambre
                .soltar(suelta, objetivo, SEGADORES_POR_SUELTA, self.armadas);
        }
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
            .or_else(|| self.minas.recibir_disparo(punto, radio))
            .or_else(|| self.flotantes.recibir_disparo(punto, radio))
            .or_else(|| self.cultivos.recibir_disparo(punto, radio))
            .or_else(|| self.fumigadores.recibir_disparo(punto, radio))
    }

    pub fn flotar_en(&mut self, nivel: f32) {
        self.flotantes.flotar_en(nivel);
    }

    pub fn metros_achicados(&self) -> f32 {
        self.flotantes.metros_achicados()
    }

    pub fn barrer_con_los_chorros(&mut self) -> Vec<Vec3> {
        self.flotantes
            .puntos_del_chorro()
            .into_iter()
            .filter_map(|(punto, radio)| self.enjambre.derribar_en(punto, radio))
            .collect()
    }

    pub fn cruza_un_chorro(&mut self, nave: Vec2) -> bool {
        self.flotantes.moja_a(nave)
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        if let Some(segador) = self.enjambre.embestir(lugar, radio) {
            return Some(segador);
        }
        self.flota
            .embestir(lugar, radio)
            .or_else(|| self.minas.embestir(lugar, radio))
            .or_else(|| self.cultivos.choca_con(lugar, radio))
            .or_else(|| self.fumigadores.choca_con(lugar, radio))
    }
}
