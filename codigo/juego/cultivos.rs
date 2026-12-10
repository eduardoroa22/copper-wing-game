use glam::{Vec2, Vec3};

use super::amenazas::Baja;
use super::piezas::{Pieza, Piezas, caja};
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::utilidades::Azar;

const SEPARACION_DE_TERRAZAS: f32 = 48.0;
const PROFUNDIDAD_DE_ENTRADA: f32 = -470.0;
const LIMITE_TRASERO: f32 = 30.0;
const ALTURA_DEL_PASTO: f32 = -27.0;
const GROSOR_DEL_PASTO: f32 = 1.4;
const GROSOR_DE_LA_TIERRA: f32 = 2.5;
const ANCHO_MINIMO: f32 = 28.0;
const ANCHO_MAXIMO: f32 = 46.0;
const FONDO_MINIMO: f32 = 22.0;
const FONDO_MAXIMO: f32 = 34.0;
const LATERAL_MAXIMO: f32 = 40.0;
const PROBABILIDAD_DE_ESPANTAPAJAROS: f32 = 0.35;
const ALTO_DEL_POSTE: f32 = 5.0;
const LADO_DE_LA_CABEZA: f32 = 2.4;
const RADIO_DEL_ESPANTAPAJAROS: f32 = 1.8;
const VIDA_DEL_ESPANTAPAJAROS: u32 = 4;
const ALCANCE_LEJANO: f32 = -200.0;
const ALCANCE_CERCANO: f32 = -35.0;
const ESPERA_MINIMA: f32 = 3.0;
const ESPERA_MAXIMA: f32 = 4.5;
const VELOCIDAD_DEL_TIRO: f32 = 90.0;
const SEMILLA: u32 = 4242;

struct Terraza {
    centro: Vec3,
    medidas: Vec2,
}

struct Espantapajaros {
    cabeza: Vec3,
    vida: u32,
    espera: f32,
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
}

impl Cultivos {
    pub fn nuevos() -> Self {
        Self {
            terrazas: Vec::new(),
            espantapajaros: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            distancia_a_la_siguiente: 0.0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, siembra: Siembra) {
        let avance = siembra.velocidad_de_avance * delta;
        let blanco = siembra.objetivo.extend(0.0);
        for terraza in &mut self.terrazas {
            terraza.centro.z += avance;
        }
        for vigia in &mut self.espantapajaros {
            vigia.cabeza.z += avance;
            if atrapa(siembra.trampa, vigia.cabeza) {
                continue;
            }
            vigia.espera -= delta;
            let esta_a_tiro = vigia.cabeza.z > ALCANCE_LEJANO && vigia.cabeza.z < ALCANCE_CERCANO;
            if siembra.estan_armados && esta_a_tiro && vigia.espera <= 0.0 {
                vigia.espera = self.azar.entre(ESPERA_MINIMA, ESPERA_MAXIMA);
                let rumbo = (blanco - vigia.cabeza).normalize_or(Vec3::Z);
                siembra
                    .disparos
                    .lanzar(vigia.cabeza, rumbo * VELOCIDAD_DEL_TIRO);
            }
        }
        self.terrazas
            .retain(|terraza| terraza.centro.z <= LIMITE_TRASERO);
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
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnSilo,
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
            let [ancho, fondo] = terraza.medidas.to_array();
            let tierra = terraza.centro - Vec3::Y * (GROSOR_DEL_PASTO + GROSOR_DE_LA_TIERRA) * 0.5;
            piezas.push((
                Pieza::Pasto,
                caja(terraza.centro, Vec3::new(ancho, GROSOR_DEL_PASTO, fondo)),
            ));
            piezas.push((
                Pieza::Tierra,
                caja(
                    tierra,
                    Vec3::new(ancho * 0.92, GROSOR_DE_LA_TIERRA, fondo * 0.92),
                ),
            ));
        }
        for vigia in &self.espantapajaros {
            let pie = Vec3::new(vigia.cabeza.x, ALTURA_DEL_PASTO, vigia.cabeza.z);
            let poste = pie + Vec3::Y * ALTO_DEL_POSTE * 0.5;
            let brazos = pie + Vec3::Y * ALTO_DEL_POSTE * 0.7;
            let ojo = vigia.cabeza + Vec3::new(0.0, 0.2, LADO_DE_LA_CABEZA * 0.5 + 0.1);
            piezas.push((
                Pieza::Madera,
                caja(poste, Vec3::new(0.5, ALTO_DEL_POSTE, 0.5)),
            ));
            piezas.push((Pieza::Madera, caja(brazos, Vec3::new(4.4, 0.45, 0.45))));
            piezas.push((
                Pieza::Acero,
                caja(vigia.cabeza, Vec3::splat(LADO_DE_LA_CABEZA)),
            ));
            piezas.push((Pieza::Ojo, caja(ojo, Vec3::new(0.9, 0.5, 0.3))));
        }
    }

    #[cfg(test)]
    pub fn cabezas(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.espantapajaros.iter().map(|vigia| vigia.cabeza)
    }

    fn indice_del_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        let alcance = RADIO_DEL_ESPANTAPAJAROS + radio;
        self.espantapajaros
            .iter()
            .position(|vigia| vigia.cabeza.distance_squared(punto) <= alcance * alcance)
    }

    fn sembrar(&mut self) {
        let medidas = Vec2::new(
            self.azar.entre(ANCHO_MINIMO, ANCHO_MAXIMO),
            self.azar.entre(FONDO_MINIMO, FONDO_MAXIMO),
        );
        let lateral = self.azar.entre(-LATERAL_MAXIMO, LATERAL_MAXIMO);
        let centro = Vec3::new(
            lateral,
            ALTURA_DEL_PASTO - GROSOR_DEL_PASTO * 0.5,
            PROFUNDIDAD_DE_ENTRADA,
        );
        self.terrazas.push(Terraza { centro, medidas });
        if self.azar.fraccion() >= PROBABILIDAD_DE_ESPANTAPAJAROS {
            return;
        }
        let desvio = self.azar.entre(-medidas.x * 0.3, medidas.x * 0.3);
        let altura = ALTURA_DEL_PASTO + ALTO_DEL_POSTE + LADO_DE_LA_CABEZA * 0.5;
        let espera = self.azar.entre(0.0, ESPERA_MAXIMA);
        self.espantapajaros.push(Espantapajaros {
            cabeza: Vec3::new(lateral + desvio, altura, PROFUNDIDAD_DE_ENTRADA),
            vida: VIDA_DEL_ESPANTAPAJAROS,
            espera,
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
