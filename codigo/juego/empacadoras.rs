use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::coreografia::{Cuerpo, EN_FILA, Estilo, Lado, Perfil, Vuelo, puesto_suelto};
use super::escudo::{Escudo, Golpe};
use super::pacas::Pacas;
use super::piezas::{DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello};
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::motor::Resplandor;
use crate::utilidades::Azar;

pub const CUERPO_DE_LA_EMPACADORA: Cuerpo = Cuerpo {
    tamanio: 14.0,
    medio: Vec3::new(7.0, 5.5, 6.4),
    radio: 6.2,
};

const ESTILO: Estilo = Estilo {
    distancia: -120.0,
    fraccion_lejos: 0.9,
    fraccion_cerca: 0.03,
    amplitud: Vec2::new(5.0, 1.5),
    ritmo: Vec2::new(0.6, 0.5),
    alabeo: 0.15,
};

const PERFIL: Perfil = Perfil {
    cuerpo: CUERPO_DE_LA_EMPACADORA,
    rapidez: 34.0,
    entrada: (30.0, 40.0),
    giro: (150.0, 190.0),
    ataque: (118.0, 132.0),
    dispersion: Vec2::new(10.0, 3.0),
    zona: Vec2::new(24.0, 12.0),
    margen: 1.0,
};

pub const VIDA_DE_LA_EMPACADORA: u32 = 22;
pub const DANIO_EN_LA_BOCA: u32 = 5;
const BOCA_DEL_MODELO: Vec3 = Vec3::new(0.0, -0.05, 0.47);
const RADIO_DE_LA_BOCA: f32 = 3.2;
const BAJADA_SOBRE_LAS_TERRAZAS: f32 = 6.0;
const CERRADA: f32 = 3.2;
const ABRIENDOSE: f32 = 0.8;
const ABIERTA: f32 = 1.8;
const DISTANCIA_DE_TIRO: (f32, f32) = (-200.0, -45.0);
const COLOR_DEL_AVISO: [f32; 4] = [1.2, 0.5, 0.05, 0.5];
const RADIO_DEL_AVISO: f32 = 3.6;
const LIMITE_TRASERO: f32 = 25.0;
const CICLOS_ANTES_DE_IRSE: f32 = 3.0;
const ALTURA_DE_LA_RETIRADA: f32 = -40.0;
const SEMILLA: u32 = 2718;

struct Empacadora {
    vuelo: Vuelo,
    vida: u32,
    destello: f32,
    reloj_de_la_boca: f32,
    va_armada: bool,
    escudo: Escudo,
}

pub struct Empacadoras {
    lista: Vec<Empacadora>,
    azar: Azar,
}

impl Empacadora {
    fn momento_de_la_boca(&self) -> f32 {
        self.reloj_de_la_boca % (CERRADA + ABRIENDOSE + ABIERTA)
    }

    fn se_esta_abriendo(&self) -> bool {
        let momento = self.momento_de_la_boca();
        self.vuelo.tiempo_en_combate().is_some()
            && (CERRADA..CERRADA + ABRIENDOSE).contains(&momento)
    }

    fn boca_abierta(&self) -> bool {
        self.vuelo.tiempo_en_combate().is_some()
            && self.momento_de_la_boca() >= CERRADA + ABRIENDOSE
    }

    fn subida_de_la_plancha(&self) -> f32 {
        if self.boca_abierta() {
            1.0
        } else if self.se_esta_abriendo() {
            (self.momento_de_la_boca() - CERRADA) / ABRIENDOSE
        } else {
            0.0
        }
    }

    fn boca(&self) -> Vec3 {
        self.vuelo
            .transformacion()
            .transform_point3(BOCA_DEL_MODELO)
    }

    fn a_tiro(&self) -> bool {
        self.vuelo
            .ancla_de_combate()
            .is_some_and(|ancla| ancla.z > DISTANCIA_DE_TIRO.0 && ancla.z < DISTANCIA_DE_TIRO.1)
    }
}

impl Empacadoras {
    pub fn nuevas() -> Self {
        Self {
            lista: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
        }
    }

    pub fn lanzar(&mut self, lado: Lado, objetivo: Vec2, armada: bool) {
        let ancla = objetivo.clamp(-PERFIL.zona, PERFIL.zona);
        let mut plan = PERFIL.adelantamiento(lado, ancla, 0.0, &mut self.azar);
        let bajada = (ancla.y - BAJADA_SOBRE_LAS_TERRAZAS).max(-PERFIL.zona.y) - ancla.y;
        plan.ataque.y = plan.ataque.y.min(bajada);
        let guion = PERFIL.guion_desde_atras(&plan, ancla, EN_FILA, puesto_suelto(0.0));
        let fase = self.azar.entre(0.0, PI * 2.0);
        self.lista.push(Empacadora {
            vuelo: Vuelo::coreografiado(guion, fase, ESTILO, CUERPO_DE_LA_EMPACADORA),
            vida: VIDA_DE_LA_EMPACADORA,
            destello: 0.0,
            reloj_de_la_boca: 0.0,
            va_armada: armada,
            escudo: Escudo::default(),
        });
    }

    pub fn actualizar(
        &mut self,
        delta: f32,
        avance: f32,
        objetivo: Vec2,
        pacas: &mut Pacas,
        trampa: Option<Trampa>,
    ) {
        for empacadora in &mut self.lista {
            apagar_destello(&mut empacadora.destello, delta);
            empacadora.escudo.apagar(delta);
            if atrapa(trampa, empacadora.vuelo.posicion()) {
                continue;
            }
            empacadora.vuelo.actualizar(delta, avance, objetivo);
            if empacadora.vuelo.tiempo_en_combate().is_none() {
                continue;
            }
            if empacadora.reloj_de_la_boca > CICLOS_ANTES_DE_IRSE * (CERRADA + ABRIENDOSE + ABIERTA)
            {
                empacadora.vuelo.retirarse(ALTURA_DE_LA_RETIRADA);
                continue;
            }
            let estaba_cerrada = !empacadora.boca_abierta();
            empacadora.reloj_de_la_boca += delta;
            let dispara = empacadora.va_armada && empacadora.a_tiro();
            if estaba_cerrada && empacadora.boca_abierta() && dispara {
                pacas.lanzar(empacadora.boca(), objetivo.extend(0.0));
            }
        }
        self.lista
            .retain(|empacadora| !empacadora.vuelo.ha_terminado(LIMITE_TRASERO));
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let alcance_de_la_boca = RADIO_DE_LA_BOCA + radio;
        let por_la_boca = self.lista.iter().position(|empacadora| {
            empacadora.boca_abierta()
                && empacadora.boca().distance_squared(punto)
                    <= alcance_de_la_boca * alcance_de_la_boca
        });
        match por_la_boca {
            Some(indice) => self.herir(indice, DANIO_EN_LA_BOCA, punto),
            None => {
                let indice = self
                    .lista
                    .iter()
                    .position(|empacadora| empacadora.vuelo.toca(punto, radio))?;
                let empacadora = &mut self.lista[indice];
                let golpe = if empacadora.vuelo.tiempo_en_combate().is_some() {
                    let desde_el_centro = punto - empacadora.vuelo.posicion();
                    empacadora.escudo.golpear(Vec3::Z, desde_el_centro, radio)
                } else {
                    Golpe::Entra(1)
                };
                let (lugar, suceso) = match golpe {
                    Golpe::Entra(danio) => return self.herir(indice, danio, punto),
                    Golpe::Rebota => (punto, Suceso::CascoBlindado),
                    Golpe::LoRompe => (empacadora.boca(), Suceso::EscudoRoto),
                };
                Some(Baja { lugar, suceso })
            }
        }
    }

    fn herir(&mut self, indice: usize, danio: u32, punto: Vec3) -> Option<Baja> {
        let empacadora = &mut self.lista[indice];
        empacadora.vida = empacadora.vida.saturating_sub(danio);
        if empacadora.vida > 0 {
            empacadora.destello = DURACION_DEL_DESTELLO;
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.lista.swap_remove(indice).vuelo.posicion(),
            suceso: Suceso::EmpacadoraDerribada,
        })
    }

    pub fn embestir(&self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        self.activas()
            .find(|empacadora| {
                empacadora.vuelo.es_peligroso() && empacadora.vuelo.toca(lugar, radio)
            })
            .map(|empacadora| empacadora.vuelo.posicion())
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for empacadora in self.activas() {
            piezas.push((
                Pieza::Empacadora,
                empacadora.vuelo.transformacion(),
                fuerza_del_destello(empacadora.destello),
            ));
            empacadora.escudo.agregar_pieza(
                empacadora.vuelo.transformacion(),
                empacadora.subida_de_la_plancha(),
                piezas,
            );
        }
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.activas()
            .filter(|empacadora| empacadora.se_esta_abriendo() || empacadora.boca_abierta())
            .map(|empacadora| {
                let fuerza = if empacadora.boca_abierta() { 1.0 } else { 0.5 };
                Resplandor::redondo(empacadora.boca(), RADIO_DEL_AVISO, COLOR_DEL_AVISO)
                    .atenuado(fuerza)
            })
    }

    pub fn puntos_debiles(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.activas()
            .filter(|empacadora| empacadora.boca_abierta())
            .map(|empacadora| (empacadora.boca(), RADIO_DE_LA_BOCA))
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.activas().map(|empacadora| Blanco {
            centro: if empacadora.boca_abierta() {
                empacadora.boca()
            } else {
                empacadora.vuelo.posicion()
            },
            velocidad: empacadora.vuelo.velocidad(),
            radio: CUERPO_DE_LA_EMPACADORA.radio,
        })
    }

    #[cfg(test)]
    pub fn peligros(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.activas()
            .filter(|empacadora| empacadora.vuelo.es_peligroso())
            .map(|empacadora| (empacadora.vuelo.posicion(), CUERPO_DE_LA_EMPACADORA.radio))
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        self.lista
            .iter()
            .find(|empacadora| empacadora.vuelo.avisa_por_detras())
            .map(|empacadora| empacadora.vuelo.posicion())
    }

    #[cfg(test)]
    pub fn vuelos(&self) -> impl Iterator<Item = &Vuelo> + '_ {
        self.lista.iter().map(|empacadora| &empacadora.vuelo)
    }

    fn activas(&self) -> impl Iterator<Item = &Empacadora> + '_ {
        self.lista
            .iter()
            .filter(|empacadora| empacadora.vuelo.esta_activo())
    }
}
