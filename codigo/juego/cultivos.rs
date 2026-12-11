use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::escenario::{
    ALTURA_DE_LA_CABEZA, RADIO_DE_LA_CABEZA, baliza_del_espantapajaros, boca_del_espantapajaros,
    forma_de_la_terraza, forma_del_espantapajaros,
};
use super::piezas::{DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello};
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const SEPARACION_DE_TERRAZAS: f32 = 48.0;
const PROFUNDIDAD_DE_ENTRADA: f32 = -470.0;
const LIMITE_TRASERO: f32 = 30.0;
const ALTURA_DEL_PASTO: f32 = -27.0;
const ANCHO_MINIMO: f32 = 28.0;
const ANCHO_MAXIMO: f32 = 44.0;
const ESTIRAMIENTO_MINIMO: f32 = 0.75;
const ESTIRAMIENTO_MAXIMO: f32 = 1.1;
const LATERAL_MINIMO: f32 = 6.0;
const LATERAL_MAXIMO: f32 = 40.0;
const PROBABILIDAD_DE_CAMBIAR_DE_LADO: f32 = 0.75;
const PROBABILIDAD_DE_ESPANTAPAJAROS: f32 = 0.35;
const HOLGURA_DEL_CHOQUE: f32 = 0.3;
const AVISO_ANTES_DEL_TIRO: f32 = 0.8;
const RADIO_DE_LA_BALIZA: f32 = 2.4;
const COLOR_DE_LA_BALIZA: [f32; 4] = [1.3, 0.08, 0.04, 0.6];
const NUCLEO_DE_LA_BALIZA: [f32; 3] = [1.0, 0.85, 0.7];
const TAMANIO_DEL_NUCLEO_DE_LA_BALIZA: f32 = 0.3;
const RITMO_DEL_DESTELLO: f32 = 24.0;
const VIDA_DEL_ESPANTAPAJAROS: u32 = 4;
const ALCANCE_LEJANO: f32 = -200.0;
const ALCANCE_CERCANO: f32 = -35.0;
const ESPERA_MINIMA: f32 = 3.0;
const ESPERA_MAXIMA: f32 = 4.5;
const VELOCIDAD_DEL_TIRO: f32 = 90.0;
const SEMILLA: u32 = 4242;

struct Terraza {
    suelo: Vec3,
    ancho: f32,
    estiramiento: f32,
    giro: f32,
}

struct Espantapajaros {
    cabeza: Vec3,
    vida: u32,
    espera: f32,
    rumbo: f32,
    esta_apuntando: bool,
    destello: f32,
}

pub struct Siembra<'a> {
    pub velocidad_de_avance: f32,
    pub hay_siembra: bool,
    pub estan_armados: bool,
    pub objetivo: Vec2,
    pub disparos: &'a mut Proyectiles,
    pub trampa: Option<Trampa>,
}

pub struct Cultivos {
    terrazas: Vec<Terraza>,
    espantapajaros: Vec<Espantapajaros>,
    azar: Azar,
    distancia_a_la_siguiente: f32,
    lado: f32,
}

impl Cultivos {
    pub fn nuevos() -> Self {
        Self {
            terrazas: Vec::new(),
            espantapajaros: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            distancia_a_la_siguiente: 0.0,
            lado: 1.0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, siembra: Siembra) {
        let avance = siembra.velocidad_de_avance * delta;
        let blanco = siembra.objetivo.extend(0.0);
        for terraza in &mut self.terrazas {
            terraza.suelo.z += avance;
        }
        for vigia in &mut self.espantapajaros {
            vigia.cabeza.z += avance;
            vigia.esta_apuntando = false;
            apagar_destello(&mut vigia.destello, delta);
            if atrapa(siembra.trampa, vigia.cabeza) {
                continue;
            }
            let mira = blanco - vigia.cabeza;
            vigia.rumbo = mira.x.atan2(mira.z);
            vigia.espera -= delta;
            let esta_a_tiro = vigia.cabeza.z > ALCANCE_LEJANO && vigia.cabeza.z < ALCANCE_CERCANO;
            let esta_listo = siembra.estan_armados && esta_a_tiro;
            vigia.esta_apuntando = esta_listo && vigia.espera <= AVISO_ANTES_DEL_TIRO;
            if esta_listo && vigia.espera <= 0.0 {
                vigia.espera = self.azar.entre(ESPERA_MINIMA, ESPERA_MAXIMA);
                let boca = boca_del_espantapajaros(vigia.cabeza, vigia.rumbo);
                let rumbo = (blanco - boca).normalize_or(Vec3::Z);
                siembra.disparos.lanzar(boca, rumbo * VELOCIDAD_DEL_TIRO);
            }
        }
        self.terrazas
            .retain(|terraza| terraza.suelo.z <= LIMITE_TRASERO);
        self.espantapajaros
            .retain(|vigia| vigia.cabeza.z <= LIMITE_TRASERO);
        self.distancia_a_la_siguiente -= avance;
        if siembra.hay_siembra && self.distancia_a_la_siguiente <= 0.0 {
            self.distancia_a_la_siguiente = SEPARACION_DE_TERRAZAS;
            self.sembrar();
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.indice_del_que_toca(punto, radio)?;
        let vigia = &mut self.espantapajaros[indice];
        vigia.vida -= 1;
        if vigia.vida > 0 {
            vigia.destello = DURACION_DEL_DESTELLO;
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        let caido = self.espantapajaros.swap_remove(indice);
        Some(Baja {
            lugar: caido.cabeza,
            suceso: Suceso::EspantapajarosDerribado,
        })
    }

    pub fn choca_con(&self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self.indice_del_que_toca(lugar, radio)?;
        Some(self.espantapajaros[indice].cabeza)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for terraza in &self.terrazas {
            let forma = forma_de_la_terraza(
                terraza.suelo,
                terraza.ancho,
                terraza.estiramiento,
                terraza.giro,
            );
            piezas.push((Pieza::TerrazaFlotante, forma, 0.0));
        }
        for vigia in &self.espantapajaros {
            let forma = forma_del_espantapajaros(vigia.cabeza, vigia.rumbo);
            let fuerza = fuerza_del_destello(vigia.destello);
            piezas.push((Pieza::Espantapajaros, forma, fuerza));
        }
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.espantapajaros
            .iter()
            .filter(|vigia| vigia.esta_apuntando)
            .map(|vigia| {
                let pulso = 1.0 + 0.35 * (vigia.espera * RITMO_DEL_DESTELLO).sin();
                let lugar = baliza_del_espantapajaros(vigia.cabeza, vigia.rumbo);
                Resplandor::redondo(lugar, RADIO_DE_LA_BALIZA * pulso, COLOR_DE_LA_BALIZA)
                    .con_nucleo(NUCLEO_DE_LA_BALIZA, TAMANIO_DEL_NUCLEO_DE_LA_BALIZA)
            })
    }

    pub fn blancos(&self, avance: f32) -> impl Iterator<Item = Blanco> + '_ {
        self.espantapajaros.iter().map(move |vigia| Blanco {
            centro: vigia.cabeza,
            velocidad: Vec3::new(0.0, 0.0, avance),
            radio: RADIO_DE_LA_CABEZA + HOLGURA_DEL_CHOQUE,
        })
    }

    #[cfg(test)]
    pub fn cabezas(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.espantapajaros.iter().map(|vigia| vigia.cabeza)
    }

    fn indice_del_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        let alcance = RADIO_DE_LA_CABEZA + HOLGURA_DEL_CHOQUE + radio;
        self.espantapajaros
            .iter()
            .position(|vigia| vigia.cabeza.distance_squared(punto) <= alcance * alcance)
    }

    fn sembrar(&mut self) {
        let ancho = self.azar.entre(ANCHO_MINIMO, ANCHO_MAXIMO);
        if self.azar.fraccion() < PROBABILIDAD_DE_CAMBIAR_DE_LADO {
            self.lado = -self.lado;
        }
        let lateral = self.lado * self.azar.entre(LATERAL_MINIMO, LATERAL_MAXIMO);
        self.terrazas.push(Terraza {
            suelo: Vec3::new(lateral, ALTURA_DEL_PASTO, PROFUNDIDAD_DE_ENTRADA),
            ancho,
            estiramiento: self.azar.entre(ESTIRAMIENTO_MINIMO, ESTIRAMIENTO_MAXIMO),
            giro: self.azar.entre(0.0, TAU),
        });
        if self.azar.fraccion() >= PROBABILIDAD_DE_ESPANTAPAJAROS {
            return;
        }
        let desvio = self.azar.entre(-ancho * 0.3, ancho * 0.3);
        let altura = ALTURA_DEL_PASTO + ALTURA_DE_LA_CABEZA;
        let espera = self.azar.entre(0.0, ESPERA_MAXIMA);
        self.espantapajaros.push(Espantapajaros {
            cabeza: Vec3::new(lateral + desvio, altura, PROFUNDIDAD_DE_ENTRADA),
            vida: VIDA_DEL_ESPANTAPAJAROS,
            espera,
            rumbo: 0.0,
            esta_apuntando: false,
            destello: 0.0,
        });
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Cultivos, Siembra, VIDA_DEL_ESPANTAPAJAROS};
    use crate::juego::proyectiles::Proyectiles;
    use crate::juego::sucesos::Suceso;
    use glam::Vec2;

    fn avanzar(cultivos: &mut Cultivos, disparos: &mut Proyectiles, segundos: f32, armados: bool) {
        for _ in 0..(segundos * 60.0) as u32 {
            let siembra = Siembra {
                velocidad_de_avance: 70.0,
                hay_siembra: true,
                estan_armados: armados,
                objetivo: Vec2::new(0.0, -20.0),
                disparos: &mut *disparos,
                trampa: None,
            };
            cultivos.actualizar(1.0 / 60.0, siembra);
        }
    }

    #[test]
    fn las_terrazas_traen_espantapajaros_que_solo_disparan_armados() {
        let mut cultivos = Cultivos::nuevos();
        let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
        avanzar(&mut cultivos, &mut disparos, 12.0, false);
        assert!(cultivos.terrazas.len() > 5);
        assert!(cultivos.cabezas().count() > 0);
        assert_eq!(disparos.transformaciones().count(), 0);
        avanzar(&mut cultivos, &mut disparos, 8.0, true);
        assert!(disparos.transformaciones().count() > 0);
    }

    #[test]
    fn un_espantapajaros_cae_tras_varios_disparos_y_se_puede_rozar() {
        let mut cultivos = Cultivos::nuevos();
        let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
        avanzar(&mut cultivos, &mut disparos, 12.0, false);
        let cabeza = cultivos.cabezas().next().unwrap_or_default();
        assert!(cultivos.choca_con(cabeza, 1.0).is_some());
        let mut ultimo = None;
        for _ in 0..VIDA_DEL_ESPANTAPAJAROS {
            ultimo = cultivos
                .recibir_disparo(cabeza, 0.5)
                .map(|baja| baja.suceso);
        }
        assert_eq!(ultimo, Some(Suceso::EspantapajarosDerribado));
        assert!(cultivos.cabezas().all(|otra| otra != cabeza));
    }
}
