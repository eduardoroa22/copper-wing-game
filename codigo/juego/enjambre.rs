mod escuadras;

use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::amenazas::Blanco;
use super::coreografia::{Cuerpo, DE_FRENTE, Estilo, Formacion, Maniobra, Perfil, Vuelo};
use super::proyectiles::Proyectiles;
use super::trampa::{Trampa, atrapa};
use crate::utilidades::Azar;

const PRIMERA_OLEADA: f32 = 2.5;
const OLEADAS_SIN_DISPAROS: u32 = 1;
const INTERVALO_DE_OLEADAS: f32 = 5.0;
const PROFUNDIDAD_DE_ENTRADA: f32 = -430.0;
const LIMITE_TRASERO: f32 = 18.0;
const DISPERSION_DE_ENTRADA: Vec2 = Vec2::new(12.0, 7.0);
const ZONA_DE_VUELO: Vec2 = Vec2::new(28.0, 15.0);
const DISTANCIA_DE_TIRO_LEJANA: f32 = -260.0;
const DISTANCIA_DE_TIRO_CERCANA: f32 = -30.0;
const ESPERA_DE_TIRO_MINIMA: f32 = 1.8;
const ESPERA_DE_TIRO_MAXIMA: f32 = 3.6;
const VELOCIDAD_DEL_TIRO: f32 = 115.0;
const SEMILLA: u32 = 913;

pub const CUERPO_DEL_SEGADOR: Cuerpo = Cuerpo {
    tamanio: 4.4,
    medio: Vec3::new(2.2, 1.6, 2.2),
    radio: 2.0,
};

const ESTILO_DEL_SEGADOR: Estilo = Estilo {
    distancia: -95.0,
    fraccion_lejos: 0.85,
    fraccion_cerca: 0.28,
    amplitud: Vec2::new(7.0, 2.5),
    ritmo: Vec2::new(1.3, 0.9),
    alabeo: 0.6,
};

const PERFIL_DEL_SEGADOR: Perfil = Perfil {
    cuerpo: CUERPO_DEL_SEGADOR,
    rapidez: 52.0,
    entrada: (25.0, 40.0),
    giro: (150.0, 250.0),
    ataque: (95.0, 115.0),
    dispersion: Vec2::new(10.0, 5.0),
    zona: ZONA_DE_VUELO,
    margen: 1.5,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Escuadra {
    pub maniobra: Maniobra,
    pub formacion: Formacion,
    pub armada: bool,
}

struct Segador {
    vuelo: Vuelo,
    espera_de_tiro: f32,
    va_armado: bool,
}

pub struct Acoso<'a> {
    pub objetivo: Vec2,
    pub velocidad_de_avance: f32,
    pub disparos: &'a mut Proyectiles,
    pub hay_tregua: bool,
    pub trampa: Option<Trampa>,
}

pub struct Enjambre {
    segadores: Vec<Segador>,
    azar: Azar,
    espera_de_oleada: f32,
    oleadas_lanzadas: u32,
}

impl Enjambre {
    pub fn nuevo() -> Self {
        Self {
            segadores: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            espera_de_oleada: PRIMERA_OLEADA,
            oleadas_lanzadas: 0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, acoso: Acoso) {
        self.espera_de_oleada -= delta;
        if self.espera_de_oleada <= 0.0 && !acoso.hay_tregua {
            self.espera_de_oleada = INTERVALO_DE_OLEADAS;
            self.lanzar_oleada(acoso.objetivo);
        }
        let blanco = acoso.objetivo.extend(0.0);
        for segador in &mut self.segadores {
            if atrapa(acoso.trampa, segador.vuelo.posicion()) {
                continue;
            }
            segador
                .vuelo
                .actualizar(delta, acoso.velocidad_de_avance, acoso.objetivo);
            segador.espera_de_tiro -= delta;
            if segador.puede_tirar() {
                segador.espera_de_tiro = self
                    .azar
                    .entre(ESPERA_DE_TIRO_MINIMA, ESPERA_DE_TIRO_MAXIMA);
                let origen = segador.vuelo.posicion();
                let rumbo = (blanco - origen).normalize_or(Vec3::Z);
                acoso.disparos.lanzar(origen, rumbo * VELOCIDAD_DEL_TIRO);
            }
        }
        self.segadores
            .retain(|segador| !segador.vuelo.ha_terminado(LIMITE_TRASERO));
    }

    pub(super) fn agregar(&mut self, vuelo: Vuelo, va_armado: bool) {
        let espera_de_tiro = self.azar.entre(0.0, ESPERA_DE_TIRO_MAXIMA);
        self.segadores.push(Segador {
            vuelo,
            espera_de_tiro,
            va_armado,
        });
    }

    pub fn derribar_en(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self
            .segadores
            .iter()
            .position(|segador| segador.vuelo.toca(punto, radio))?;
        Some(self.segadores.swap_remove(indice).vuelo.posicion())
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self
            .segadores
            .iter()
            .position(|segador| segador.vuelo.es_peligroso() && segador.vuelo.toca(lugar, radio))?;
        Some(self.segadores.swap_remove(indice).vuelo.posicion())
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.activos().map(|segador| segador.vuelo.transformacion())
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.activos().map(|segador| Blanco {
            centro: segador.vuelo.posicion(),
            velocidad: segador.vuelo.velocidad(),
            radio: CUERPO_DEL_SEGADOR.radio,
        })
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        self.segadores
            .iter()
            .find(|segador| segador.vuelo.avisa_por_detras())
            .map(|segador| segador.vuelo.posicion())
    }

    #[cfg(test)]
    pub fn vuelos(&self) -> impl Iterator<Item = &Vuelo> + '_ {
        self.segadores.iter().map(|segador| &segador.vuelo)
    }

    fn activos(&self) -> impl Iterator<Item = &Segador> + '_ {
        self.segadores
            .iter()
            .filter(|segador| segador.vuelo.esta_activo())
    }

    fn lanzar_oleada(&mut self, objetivo: Vec2) {
        let desvio = Vec2::new(
            self.azar
                .entre(-DISPERSION_DE_ENTRADA.x, DISPERSION_DE_ENTRADA.x),
            self.azar
                .entre(-DISPERSION_DE_ENTRADA.y, DISPERSION_DE_ENTRADA.y),
        );
        let centro = (objetivo + desvio)
            .clamp(-ZONA_DE_VUELO, ZONA_DE_VUELO)
            .extend(PROFUNDIDAD_DE_ENTRADA);
        let formacion = DE_FRENTE[self.azar.indice(DE_FRENTE.len())];
        let fase = self.azar.entre(0.0, PI * 2.0);
        let va_armado = self.oleadas_lanzadas >= OLEADAS_SIN_DISPAROS;
        self.oleadas_lanzadas += 1;
        for puesto in formacion.puestos {
            let ancla = centro + puesto.desplazamiento;
            let vuelo = Vuelo::de_frente(ancla, fase, ESTILO_DEL_SEGADOR, CUERPO_DEL_SEGADOR);
            self.agregar(vuelo, va_armado);
        }
    }
}

impl Segador {
    fn puede_tirar(&self) -> bool {
        let esta_a_tiro = self.vuelo.ancla_de_combate().is_some_and(|ancla| {
            ancla.z > DISTANCIA_DE_TIRO_LEJANA && ancla.z < DISTANCIA_DE_TIRO_CERCANA
        });
        self.va_armado && esta_a_tiro && self.espera_de_tiro <= 0.0
    }
}

#[cfg(test)]
mod pruebas;
