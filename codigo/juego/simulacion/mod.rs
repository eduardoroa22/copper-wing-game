mod arena;
mod combate;
#[cfg(test)]
mod ensayo_de_la_arena;
mod estallido;
mod interior;
mod pantalla;
#[cfg(test)]
mod pruebas;
#[cfg(test)]
mod pruebas_de_la_arena;
#[cfg(test)]
mod pruebas_de_paredes;
mod reacciones;
mod rescate;

use super::amenazas::Amenazas;
use super::anillos_de_riego::AnillosDeRiego;
use super::arena::Arena;
use super::arsenal::Arsenal;
use super::banco_de_niebla::BancoDeNiebla;
use super::bitacora::Bitacora;
use super::campo_de_silos::CampoDeSilos;
use super::carga::ModoDeDisparo;
use super::efectos::Efectos;
use super::enjambre::Acoso;
use super::estadisticas::Estadisticas;
use super::incursion::Incursion;
use super::nave::Nave;
use super::nivel::{Itinerario, Mando, Nivel, Sector, Verdeluz};
use super::persecucion::Persecucion;
use super::proyectiles::Proyectiles;
use super::puntaje::Puntaje;
use super::recolectables::Recolectables;
use super::rescate::Rescate;
use super::sucesos::Suceso;
use super::trampa::atrapa;
use super::transmisiones::Transmisiones;
use super::tunel::Tunel;
use super::turbo::Turbo;
use crate::motor::{Entrada, Presupuesto, Tecla};

const TECLAS_DE_TURBO: [Tecla; 2] = [Tecla::ShiftLeft, Tecla::ShiftRight];
const REPARACION_POR_TRILLADOR: u32 = 3;

pub struct Simulacion {
    pub(super) nivel: Nivel,
    pub(super) tunel: Tunel,
    pub(super) riego: AnillosDeRiego,
    pub(super) nave: Nave,
    pub(super) arsenal: Arsenal,
    pub(super) turbo: Turbo,
    pub(super) silos: CampoDeSilos,
    pub(super) amenazas: Amenazas,
    pub(super) incursion: Incursion,
    pub(super) arena: Option<Arena>,
    pub(super) rescate: Rescate,
    pub(super) tiros_enemigos: Proyectiles,
    pub(super) recolectables: Recolectables,
    pub(super) transmisiones: Transmisiones,
    pub(super) efectos: Efectos,
    banco: BancoDeNiebla,
    pub(super) persecucion: Persecucion,
    pub(super) puntaje: Puntaje,
    pub(super) bitacora: Bitacora,
    pub(super) estadisticas: Estadisticas,
    semillas_recogidas: u32,
    sector_conocido: Sector,
    puntos_del_sector: u32,
    sucesos: Vec<Suceso>,
    presupuesto: Presupuesto,
    pub(super) efectos_de_velocidad: bool,
    pub(super) sensibilidad: f32,
    pub(super) modo_de_disparo: ModoDeDisparo,
}

impl Simulacion {
    pub fn nueva() -> Self {
        Self::empezar(Nivel::de(&Verdeluz, true))
    }

    fn empezar(nivel: Nivel) -> Self {
        let mut simulacion = Self {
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
            incursion: Incursion::nueva(),
            arena: None,
            rescate: Rescate::default(),
            tiros_enemigos: Proyectiles::nuevos(0.45, 2.6, 5.0),
            recolectables: Recolectables::nuevos(),
            transmisiones: Transmisiones::default(),
            efectos: Efectos::nuevos(),
            banco: BancoDeNiebla::default(),
            persecucion: Persecucion::default(),
            puntaje: Puntaje::default(),
            bitacora: Bitacora::default(),
            estadisticas: Estadisticas::default(),
            semillas_recogidas: 0,
            sucesos: Vec::new(),
            presupuesto: Presupuesto::default(),
            efectos_de_velocidad: true,
            sensibilidad: 1.0,
            modo_de_disparo: ModoDeDisparo::default(),
        };
        match simulacion.nivel.sector() {
            Sector::Incursion => simulacion.preparar_la_boca(),
            Sector::Arena => simulacion.preparar_la_arena(),
            Sector::Cosechadora => simulacion.preparar_el_asedio(),
            _ => {}
        }
        simulacion
    }

    pub fn aplicar_presupuesto(&mut self, presupuesto: Presupuesto) {
        self.presupuesto = presupuesto;
        self.silos.ajustar_densidad(presupuesto.densidad_de_silos);
        self.efectos
            .ajustar_densidad(presupuesto.densidad_de_particulas);
        self.incursion
            .ajustar_densidad(presupuesto.densidad_de_particulas);
        if let Some(arena) = &mut self.arena {
            arena.ajustar_densidad(presupuesto.densidad_de_particulas);
        }
    }

    pub fn avanzar(&mut self, entrada: &Entrada, delta: f32) -> Vec<Suceso> {
        self.regular_turbo(entrada, delta);
        self.preparar_el_vuelo(delta);
        self.nave
            .actualizar(entrada.direccion(), entrada.desvio_de_la_mira(), delta);
        self.pilotar_en_la_arena(entrada, delta);
        let blancos = self.blancos_a_tiro();
        self.arsenal
            .actualizar(entrada, &mut self.nave, &blancos, delta, &mut self.sucesos);
        self.mover_el_mundo(delta);
        self.resolver_laseres();
        self.resolver_tiros_cargados();
        self.resolver_las_minas();
        self.resolver_golpes_a_la_nave();
        let mut sucesos = self.cerrar_sucesos();
        self.reaccionar(&mut sucesos);
        self.seguir_al_nivel();
        self.persecucion.actualizar(
            self.nave.posicion(),
            self.nave.velocidad(),
            self.nave.morro(),
            delta,
        );
        if self.nave.termino_de_caer() {
            self.reiniciar();
        }
        sucesos
    }

    pub fn volver_a_empezar(&mut self) {
        self.empezar_en(self.nivel.itinerario(), self.puntaje.mejor());
    }

    pub fn empezar_en(&mut self, itinerario: &'static dyn Itinerario, mejor: u32) {
        self.puntaje = Puntaje::con_mejor(mejor);
        self.estadisticas = Estadisticas::default();
        self.reiniciar_con(Nivel::de(itinerario, false), 0);
    }

    fn reiniciar(&mut self) {
        let ante_el_jefe = self.arena.as_ref().is_some_and(Arena::llego_el_jefe);
        let nivel = self.nivel.repetir_desde(self.nivel.sector());
        self.reiniciar_con(nivel, self.puntos_del_sector);
        if ante_el_jefe {
            self.entrar_en(Arena::ante_el_trillador());
        }
    }

    fn reiniciar_con(&mut self, nivel: Nivel, puntos: u32) {
        let mut puntaje = std::mem::take(&mut self.puntaje);
        puntaje.volver_a(puntos);
        let estadisticas = self.estadisticas;
        let modo_de_disparo = self.modo_de_disparo;
        let presupuesto = self.presupuesto;
        let efectos_de_velocidad = self.efectos_de_velocidad;
        let sensibilidad = self.sensibilidad;
        *self = Self {
            puntaje,
            estadisticas,
            puntos_del_sector: puntos,
            efectos_de_velocidad,
            ..Self::empezar(nivel)
        };
        self.aplicar_presupuesto(presupuesto);
        self.fijar_sensibilidad(sensibilidad);
        self.fijar_modo_de_disparo(modo_de_disparo);
    }

    fn regular_turbo(&mut self, entrada: &Entrada, delta: f32) {
        let pide_turbo = TECLAS_DE_TURBO
            .iter()
            .any(|tecla| entrada.esta_pulsada(*tecla));
        self.turbo
            .actualizar(pide_turbo && !self.nave.esta_derribada(), delta);
    }

    fn mover_el_mundo(&mut self, delta: f32) {
        let velocidad_de_avance = self.velocidad_de_avance();
        let en_la_arena = self.vuela_en_la_arena();
        let trampa = self.arsenal.trampa();
        if !self.incursion.en_interior() && !en_la_arena && !self.hay_asedio() {
            self.silos.actualizar(velocidad_de_avance, delta);
        }
        self.tunel.actualizar(velocidad_de_avance, delta);
        self.guiar_la_incursion(velocidad_de_avance, delta);
        let boca = self.incursion.paredes_de_la_boca();
        if let Some(paredes) = boca.or(self.tunel.paredes_cercanas()) {
            self.nave.contener_entre(paredes);
        }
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
        self.amenazas.sembrar_minas(self.nivel.hay_minas());
        let hay_tregua = self.hay_tregua();
        let acoso = Acoso {
            objetivo: self.nave.posicion(),
            velocidad_de_avance,
            disparos: &mut self.tiros_enemigos,
            hay_tregua,
            trampa,
        };
        self.amenazas.actualizar(delta, acoso, &mut self.sucesos);
        self.mover_la_arena(velocidad_de_avance, delta);
        self.acompaniar_a_mateo(delta);
        self.tiros_enemigos.actualizar(delta);
        self.tiros_enemigos
            .retirar_si(|punto| atrapa(trampa, punto));
        self.desviar_los_tiros();
        let arrastre = if en_la_arena {
            0.0
        } else {
            velocidad_de_avance
        };
        self.recolectables
            .actualizar(arrastre, self.nave.posicion(), delta);
        self.transmisiones.actualizar(delta);
        self.efectos.actualizar(velocidad_de_avance, delta);
        let vuelo = self.vuelo_del_propulsor();
        self.efectos
            .avivar_propulsor(vuelo.as_ref(), velocidad_de_avance, delta);
        self.rozar_el_aire(delta);
    }

    fn cerrar_sucesos(&mut self) -> Vec<Suceso> {
        let sucesos = std::mem::take(&mut self.sucesos);
        self.reaccionar_a_la_incursion(&sucesos);
        if sucesos.contains(&Suceso::CosechadoraVencida) {
            self.nave.reparar();
            self.tiros_enemigos.vaciar();
        }
        if sucesos.contains(&Suceso::JefeDerribado) {
            (0..REPARACION_POR_TRILLADOR).for_each(|_| self.nave.curar());
        }
        if sucesos.contains(&Suceso::TamborAlDescubierto) {
            self.nave.curar();
        }
        self.contar_las_semillas(&sucesos);
        self.nivel.anotar(&sucesos);
        self.transmisiones.reaccionar(&sucesos);
        self.arsenal.reabastecer_por(&sucesos);
        self.puntaje.anotar(&sucesos);
        self.estadisticas.anotar(&sucesos);
        sucesos
    }
}
