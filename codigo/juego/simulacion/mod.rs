mod combate;
mod pantalla;
#[cfg(test)]
mod pruebas;
mod reacciones;

use super::amenazas::Amenazas;
use super::anillos_de_riego::AnillosDeRiego;
use super::arsenal::Arsenal;
use super::banco_de_niebla::BancoDeNiebla;
use super::bitacora::Bitacora;
use super::campo_de_silos::CampoDeSilos;
use super::efectos::Efectos;
use super::enjambre::Acoso;
use super::nave::Nave;
use super::nivel::{Mando, Nivel, Sector};
use super::persecucion::Persecucion;
use super::proyectiles::Proyectiles;
use super::puntaje::Puntaje;
use super::recolectables::Recolectables;
use super::sucesos::Suceso;
use super::trampa::atrapa;
use super::transmisiones::Transmisiones;
use super::tunel::Tunel;
use super::turbo::Turbo;
use crate::motor::{Entrada, Presupuesto, Tecla};

const TECLAS_DE_TURBO: [Tecla; 2] = [Tecla::ShiftLeft, Tecla::ShiftRight];
const SEMILLAS_POR_REPARACION: u32 = 7;
const REPARACION_POR_TRILLADOR: u32 = 2;

pub struct Simulacion {
    pub(super) nivel: Nivel,
    pub(super) tunel: Tunel,
    pub(super) riego: AnillosDeRiego,
    pub(super) nave: Nave,
    pub(super) arsenal: Arsenal,
    pub(super) turbo: Turbo,
    pub(super) silos: CampoDeSilos,
    pub(super) amenazas: Amenazas,
    pub(super) tiros_enemigos: Proyectiles,
    pub(super) recolectables: Recolectables,
    pub(super) transmisiones: Transmisiones,
    pub(super) efectos: Efectos,
    banco: BancoDeNiebla,
    pub(super) persecucion: Persecucion,
    pub(super) puntaje: Puntaje,
    pub(super) bitacora: Bitacora,
    semillas_recogidas: u32,
    sector_conocido: Sector,
    puntos_del_sector: u32,
    sucesos: Vec<Suceso>,
    presupuesto: Presupuesto,
}

impl Simulacion {
    pub fn nueva() -> Self {
        Self::empezar(Nivel::nuevo(true))
    }

    fn empezar(nivel: Nivel) -> Self {
        Self {
            sector_conocido: nivel.sector(),
            puntos_del_sector: 0,
            nivel,
            tunel: Tunel::default(),
            riego: AnillosDeRiego::default(),
            nave: Nave::default(),
            arsenal: Arsenal::nuevo(),
            turbo: Turbo::default(),
            silos: CampoDeSilos::nuevo(),
            amenazas: Amenazas::nuevas(),
            tiros_enemigos: Proyectiles::nuevos(0.45, 2.6, 5.0),
            recolectables: Recolectables::nuevos(),
            transmisiones: Transmisiones::default(),
            efectos: Efectos::nuevos(),
            banco: BancoDeNiebla::default(),
            persecucion: Persecucion::default(),
            puntaje: Puntaje::default(),
            bitacora: Bitacora::default(),
            semillas_recogidas: 0,
            sucesos: Vec::new(),
            presupuesto: Presupuesto::default(),
        }
    }

    pub fn aplicar_presupuesto(&mut self, presupuesto: Presupuesto) {
        self.presupuesto = presupuesto;
        self.silos.ajustar_densidad(presupuesto.densidad_de_silos);
        self.efectos
            .ajustar_densidad(presupuesto.densidad_de_particulas);
    }

    pub fn avanzar(&mut self, entrada: &Entrada, delta: f32) -> Vec<Suceso> {
        self.regular_turbo(entrada, delta);
        self.nave.actualizar(entrada.direccion(), delta);
        self.arsenal
            .actualizar(entrada, &mut self.nave, delta, &mut self.sucesos);
        self.mover_el_mundo(delta);
        self.resolver_laseres();
        self.resolver_golpes_a_la_nave();
        let mut sucesos = self.cerrar_sucesos();
        self.reaccionar(&mut sucesos);
        if self.nivel.sector() != self.sector_conocido {
            self.sector_conocido = self.nivel.sector();
            self.puntos_del_sector = self.puntaje.actual();
        }
        self.persecucion.actualizar(self.nave.posicion(), delta);
        if self.nave.termino_de_caer() || self.nivel.pide_reinicio(entrada) {
            self.reiniciar();
        }
        sucesos
    }

    pub fn volver_a_empezar(&mut self) {
        self.reiniciar_en(Sector::Campos, 0);
    }

    fn reiniciar(&mut self) {
        if self.nivel.esta_terminado() {
            self.volver_a_empezar();
        } else {
            self.reiniciar_en(self.nivel.sector(), self.puntos_del_sector);
        }
    }

    fn reiniciar_en(&mut self, sector: Sector, puntos: u32) {
        let mut puntaje = std::mem::take(&mut self.puntaje);
        puntaje.volver_a(puntos);
        let presupuesto = self.presupuesto;
        *self = Self {
            puntaje,
            puntos_del_sector: puntos,
            ..Self::empezar(Nivel::desde(sector))
        };
        self.aplicar_presupuesto(presupuesto);
    }

    fn regular_turbo(&mut self, entrada: &Entrada, delta: f32) {
        let pide_turbo = TECLAS_DE_TURBO
            .iter()
            .any(|tecla| entrada.esta_pulsada(*tecla));
        self.turbo
            .actualizar(pide_turbo && !self.nave.esta_derribada(), delta);
    }

    fn mover_el_mundo(&mut self, delta: f32) {
        let velocidad_de_avance =
            self.turbo.velocidad_de_avance() * self.nivel.factor_de_velocidad();
        let trampa = self.arsenal.trampa();
        self.silos.actualizar(velocidad_de_avance, delta);
        self.tunel.actualizar(velocidad_de_avance, delta);
        let cruzo_un_chorro = self.riego.actualizar(
            velocidad_de_avance,
            delta,
            self.nivel.hay_siembra(),
            self.nave.posicion(),
        );
        self.refrescar_con_el_riego(cruzo_un_chorro);
        self.banco.actualizar(delta);
        let mando = Mando {
            amenazas: &mut self.amenazas,
            transmisiones: &mut self.transmisiones,
            tunel: &mut self.tunel,
            objetivo: self.nave.posicion(),
            sucesos: &mut self.sucesos,
        };
        self.nivel.actualizar(delta, mando);
        self.amenazas
            .disponer(self.nivel.hay_siembra(), self.nivel.hay_fumigadores());
        let acoso = Acoso {
            objetivo: self.nave.posicion(),
            velocidad_de_avance,
            disparos: &mut self.tiros_enemigos,
            hay_tregua: !self.nivel.hay_oleadas(),
            trampa,
        };
        self.amenazas.actualizar(delta, acoso, &mut self.sucesos);
        self.tiros_enemigos.actualizar(delta);
        self.tiros_enemigos
            .retirar_si(|punto| atrapa(trampa, punto));
        self.recolectables
            .actualizar(velocidad_de_avance, self.nave.posicion(), delta);
        self.transmisiones.actualizar(delta);
        self.efectos.actualizar(velocidad_de_avance, delta);
        let tobera = (!self.nave.esta_derribada()).then(|| self.nave.tobera());
        self.efectos
            .avivar_estela(tobera, velocidad_de_avance, delta);
        if self.nave.esta_derrapando() {
            self.efectos.chispear(self.nave.posicion().extend(0.0));
        }
    }

    fn cerrar_sucesos(&mut self) -> Vec<Suceso> {
        let sucesos = std::mem::take(&mut self.sucesos);
        if sucesos.contains(&Suceso::CosechadoraVencida) {
            self.nave.reparar();
            self.tiros_enemigos.vaciar();
        }
        if sucesos.contains(&Suceso::JefeDerribado) {
            (0..REPARACION_POR_TRILLADOR).for_each(|_| self.nave.curar());
        }
        for _ in sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::SemillaRecogida)
        {
            self.semillas_recogidas += 1;
            if self
                .semillas_recogidas
                .is_multiple_of(SEMILLAS_POR_REPARACION)
            {
                self.nave.curar();
            }
        }
        self.nivel.anotar(&sucesos);
        self.transmisiones.reaccionar(&sucesos);
        self.arsenal.reabastecer_por(&sucesos);
        self.puntaje.anotar(&sucesos);
        sucesos
    }
}
