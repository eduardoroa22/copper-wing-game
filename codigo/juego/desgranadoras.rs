use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::coreografia::{Cuerpo, EN_FILA, Estilo, Lado, Perfil, Vuelo, puesto_suelto};
use super::piezas::{DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello};
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::utilidades::Azar;

pub const CUERPO_DE_LA_DESGRANADORA: Cuerpo = Cuerpo {
    tamanio: 7.0,
    medio: Vec3::new(2.1, 1.0, 3.5),
    radio: 2.8,
};

const ESTILO: Estilo = Estilo {
    distancia: -80.0,
    fraccion_lejos: 0.9,
    fraccion_cerca: 0.1,
    amplitud: Vec2::new(4.0, 2.0),
    ritmo: Vec2::new(2.1, 1.6),
    alabeo: 0.5,
};

const PERFIL: Perfil = Perfil {
    cuerpo: CUERPO_DE_LA_DESGRANADORA,
    rapidez: 78.0,
    entrada: (25.0, 35.0),
    giro: (170.0, 220.0),
    ataque: (80.0, 95.0),
    dispersion: Vec2::new(8.0, 4.0),
    zona: Vec2::new(26.0, 14.0),
    margen: 0.5,
};

pub const VIDA_DE_LA_DESGRANADORA: u32 = 8;
const RETRASO_DE_LA_PAREJA: f32 = 0.25;
const RAPIDEZ_DE_ACECHO: f32 = 6.0;
const PAUSA_ENTRE_RAFAGAS: (f32, f32) = (3.4, 4.4);
const TIROS_POR_RAFAGA: u32 = 2;
const CADENCIA: f32 = 0.14;
const VELOCIDAD_DEL_TIRO: f32 = 115.0;
const DISTANCIA_DE_TIRO: (f32, f32) = (-200.0, -35.0);
const LIMITE_TRASERO: f32 = 18.0;
const TIEMPO_DE_ACOSO: f32 = 6.0;
const ALTURA_DE_LA_RETIRADA: f32 = 60.0;
const SEMILLA: u32 = 7331;

struct Desgranadora {
    vuelo: Vuelo,
    vida: u32,
    destello: f32,
    espera_de_rafaga: f32,
    tiros_pendientes: u32,
    espera_de_tiro: f32,
    va_armada: bool,
}

pub struct Desgranadoras {
    lista: Vec<Desgranadora>,
    azar: Azar,
}

impl Desgranadoras {
    pub fn nuevas() -> Self {
        Self {
            lista: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
        }
    }

    pub fn lanzar(&mut self, lado: Lado, pareja: bool, objetivo: Vec2, armadas: bool) {
        let ancla = objetivo.clamp(-PERFIL.zona, PERFIL.zona);
        let cuantas = if pareja { 2 } else { 1 };
        for (orden, lado) in [lado, lado.contrario()]
            .into_iter()
            .take(cuantas)
            .enumerate()
        {
            let plan = PERFIL.adelantamiento(lado, ancla, 0.0, &mut self.azar);
            let puesto = puesto_suelto(orden as f32 * RETRASO_DE_LA_PAREJA);
            let guion = PERFIL.guion_desde_atras(&plan, ancla, EN_FILA, puesto);
            let fase = self.azar.entre(0.0, PI * 2.0);
            let espera_de_rafaga = self
                .azar
                .entre(PAUSA_ENTRE_RAFAGAS.0, PAUSA_ENTRE_RAFAGAS.1);
            self.lista.push(Desgranadora {
                vuelo: Vuelo::coreografiado(guion, fase, ESTILO, CUERPO_DE_LA_DESGRANADORA),
                vida: VIDA_DE_LA_DESGRANADORA,
                destello: 0.0,
                espera_de_rafaga,
                tiros_pendientes: 0,
                espera_de_tiro: 0.0,
                va_armada: armadas,
            });
        }
    }

    pub fn actualizar(
        &mut self,
        delta: f32,
        avance: f32,
        objetivo: Vec2,
        disparos: &mut Proyectiles,
        trampa: Option<Trampa>,
    ) {
        for desgranadora in &mut self.lista {
            apagar_destello(&mut desgranadora.destello, delta);
            if atrapa(trampa, desgranadora.vuelo.posicion()) {
                continue;
            }
            desgranadora.vuelo.actualizar(delta, avance, objetivo);
            desgranadora
                .vuelo
                .acercar_el_ancla(objetivo, RAPIDEZ_DE_ACECHO, delta);
            desgranadora.disparar(delta, objetivo, disparos, &mut self.azar);
            if desgranadora
                .vuelo
                .tiempo_en_combate()
                .is_some_and(|tiempo| tiempo > TIEMPO_DE_ACOSO)
            {
                desgranadora.vuelo.retirarse(ALTURA_DE_LA_RETIRADA);
            }
        }
        self.lista
            .retain(|desgranadora| !desgranadora.vuelo.ha_terminado(LIMITE_TRASERO));
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self
            .lista
            .iter()
            .position(|desgranadora| desgranadora.vuelo.toca(punto, radio))?;
        let desgranadora = &mut self.lista[indice];
        desgranadora.vida = desgranadora.vida.saturating_sub(1);
        if desgranadora.vida > 0 {
            desgranadora.destello = DURACION_DEL_DESTELLO;
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.lista.swap_remove(indice).vuelo.posicion(),
            suceso: Suceso::DesgranadoraDerribada,
        })
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self.lista.iter().position(|desgranadora| {
            desgranadora.vuelo.es_peligroso() && desgranadora.vuelo.toca(lugar, radio)
        })?;
        Some(self.lista.swap_remove(indice).vuelo.posicion())
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for desgranadora in self.activas() {
            piezas.push((
                Pieza::Desgranadora,
                desgranadora.vuelo.transformacion(),
                fuerza_del_destello(desgranadora.destello),
            ));
        }
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.activas().map(|desgranadora| Blanco {
            centro: desgranadora.vuelo.posicion(),
            velocidad: desgranadora.vuelo.velocidad(),
            radio: CUERPO_DE_LA_DESGRANADORA.radio,
        })
    }

    #[cfg(test)]
    pub fn peligros(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.activas()
            .filter(|desgranadora| desgranadora.vuelo.es_peligroso())
            .map(|desgranadora| {
                (
                    desgranadora.vuelo.posicion(),
                    CUERPO_DE_LA_DESGRANADORA.radio,
                )
            })
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        self.lista
            .iter()
            .find(|desgranadora| desgranadora.vuelo.avisa_por_detras())
            .map(|desgranadora| desgranadora.vuelo.posicion())
    }

    #[cfg(test)]
    pub fn vuelos(&self) -> impl Iterator<Item = &Vuelo> + '_ {
        self.lista.iter().map(|desgranadora| &desgranadora.vuelo)
    }

    fn activas(&self) -> impl Iterator<Item = &Desgranadora> + '_ {
        self.lista
            .iter()
            .filter(|desgranadora| desgranadora.vuelo.esta_activo())
    }
}

impl Desgranadora {
    fn disparar(
        &mut self,
        delta: f32,
        objetivo: Vec2,
        disparos: &mut Proyectiles,
        azar: &mut Azar,
    ) {
        let a_tiro = self
            .vuelo
            .ancla_de_combate()
            .is_some_and(|ancla| ancla.z > DISTANCIA_DE_TIRO.0 && ancla.z < DISTANCIA_DE_TIRO.1);
        if !self.va_armada || !a_tiro {
            return;
        }
        self.espera_de_rafaga -= delta;
        self.espera_de_tiro -= delta;
        if self.espera_de_rafaga <= 0.0 {
            self.espera_de_rafaga = azar.entre(PAUSA_ENTRE_RAFAGAS.0, PAUSA_ENTRE_RAFAGAS.1);
            self.tiros_pendientes = TIROS_POR_RAFAGA;
        }
        if self.tiros_pendientes > 0 && self.espera_de_tiro <= 0.0 {
            self.tiros_pendientes -= 1;
            self.espera_de_tiro = CADENCIA;
            let origen = self.vuelo.posicion();
            let rumbo = (objetivo.extend(0.0) - origen).normalize_or(Vec3::Z);
            disparos.lanzar(origen, rumbo * VELOCIDAD_DEL_TIRO);
        }
    }
}
