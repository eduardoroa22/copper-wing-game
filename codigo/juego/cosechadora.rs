use glam::{Mat4, Vec2, Vec3};

use super::amenazas::Baja;
use super::incursion::DURACION_DE_SUCCION;
use super::luces_de_la_cosechadora::luces_de_la_cosechadora;
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::factor_de_suavizado;

const LUGAR_LEJANO: Vec3 = Vec3::new(36.0, 34.0, -300.0);
const TAMANIO_LEJANO: f32 = 215.0;
const OJO_DE_LA_CAMARA: Vec3 = Vec3::new(0.0, 2.0, 9.0);
const TAMANIO_EN_COMBATE: f32 = 150.0;
const PROFUNDIDAD_EN_COMBATE: f32 = -165.0;
const ALTURA_EN_COMBATE: f32 = 8.0;
const DURACION_DE_LLEGADA: f32 = 5.0;
const DURACION_DE_RETIRADA: f32 = 8.0;
const INCLINACION_AL_RETIRARSE: f32 = 0.22;
const SEGUIMIENTO_LATERAL: f32 = 0.25;
const AMPLITUD_DEL_VAIVEN: f32 = 6.0;
const RITMO_DEL_VAIVEN: f32 = 0.5;
const FRENTE: f32 = 0.5 * TAMANIO_EN_COMBATE;
const MEDIO_CASCO: Vec2 = Vec2::new(0.19 * TAMANIO_EN_COMBATE, 0.23 * TAMANIO_EN_COMBATE);
const COMPUERTAS: [Vec2; 2] = [Vec2::new(-27.0, -2.0), Vec2::new(27.0, -2.0)];
const TAMBOR: Vec2 = Vec2::new(0.0, 5.0);
pub const BOCA_DEL_MODELO: Vec3 = Vec3::new(0.0, -25.0 / TAMANIO_EN_COMBATE, 0.5);
const RADIO_DE_COMPUERTA: f32 = 7.0;
const RADIO_DEL_TAMBOR: f32 = 10.0;
const VIDA_DE_COMPUERTA: u32 = 18;
const VIDA_DEL_TAMBOR: u32 = 50;
const VELOCIDAD_DEL_TIRO: f32 = 95.0;
const APERTURA_DEL_ABANICO: f32 = 0.13;
const ESPERA_DEL_TAMBOR: f32 = 1.5;
const LUGAR_AL_TRAGAR: Vec3 = Vec3::new(0.0, 33.0, -122.0);
const TAMANIO_AL_TRAGAR: f32 = 220.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Etapa {
    Lejana,
    Llegada,
    Compuertas,
    Tambor,
    Succion,
    Interior,
    Retirada,
}

pub struct PuntoDebil {
    pub lugar: Vec3,
    pub radio: f32,
    indice: usize,
}

pub struct Cosechadora {
    etapa: Etapa,
    tiempo_en_etapa: f32,
    centro: Vec2,
    vida_de_compuertas: [u32; 2],
    vida_del_tambor: u32,
    vida_total: u32,
    espera_de_tiro: f32,
}

impl Cosechadora {
    pub fn nueva() -> Self {
        Self {
            etapa: Etapa::Lejana,
            tiempo_en_etapa: 0.0,
            centro: Vec2::new(0.0, ALTURA_EN_COMBATE),
            vida_de_compuertas: [0; 2],
            vida_del_tambor: 0,
            vida_total: 1,
            espera_de_tiro: 0.0,
        }
    }

    pub fn convocar(&mut self, refuerzo: u32) {
        let reforzar = |vida: u32| vida + vida * refuerzo / 3;
        self.vida_de_compuertas = [reforzar(VIDA_DE_COMPUERTA); 2];
        self.vida_del_tambor = reforzar(VIDA_DEL_TAMBOR);
        self.vida_total = self.vida_pendiente().max(1);
        self.pasar_a(Etapa::Llegada);
    }

    pub fn actualizar(&mut self, delta: f32, objetivo: Vec2, disparos: &mut Proyectiles) {
        self.tiempo_en_etapa += delta;
        match self.etapa {
            Etapa::Lejana => {}
            Etapa::Llegada if self.tiempo_en_etapa >= DURACION_DE_LLEGADA => {
                self.pasar_a(Etapa::Compuertas);
            }
            Etapa::Retirada if self.tiempo_en_etapa >= DURACION_DE_RETIRADA => {
                self.pasar_a(Etapa::Lejana);
            }
            Etapa::Llegada | Etapa::Retirada | Etapa::Succion | Etapa::Interior => {}
            Etapa::Compuertas | Etapa::Tambor => {
                self.acompaniar(objetivo, delta);
                self.atacar(delta, objetivo.extend(0.0), disparos);
            }
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if !self.esta_en_combate() {
            return None;
        }
        let tocado = self.puntos_debiles().into_iter().find(|debil| {
            let alcance = debil.radio + radio;
            debil.lugar.distance_squared(punto) <= alcance * alcance
        });
        match tocado {
            Some(debil) => Some(Baja {
                lugar: debil.lugar,
                suceso: self.daniar(debil.indice),
            }),
            None => self.casco_detiene(punto).then_some(Baja {
                lugar: punto,
                suceso: Suceso::CascoBlindado,
            }),
        }
    }

    pub fn puntos_debiles(&self) -> Vec<PuntoDebil> {
        let debil = |lugar: Vec2, radio: f32, indice: usize| PuntoDebil {
            lugar: self.lugar_en_el_frente(lugar),
            radio,
            indice,
        };
        match self.etapa {
            Etapa::Compuertas => (0..COMPUERTAS.len())
                .filter(|indice| self.vida_de_compuertas[*indice] > 0)
                .map(|indice| debil(COMPUERTAS[indice], RADIO_DE_COMPUERTA, indice))
                .collect(),
            Etapa::Tambor => vec![debil(TAMBOR, RADIO_DEL_TAMBOR, 0)],
            _ => Vec::new(),
        }
    }

    pub fn etapa(&self) -> Etapa {
        self.etapa
    }

    pub fn esta_en_combate(&self) -> bool {
        matches!(self.etapa, Etapa::Compuertas | Etapa::Tambor)
    }

    pub fn abrir_la_boca(&mut self) {
        self.pasar_a(Etapa::Succion);
    }

    pub fn tragar(&mut self) {
        self.pasar_a(Etapa::Interior);
    }

    pub fn retirarse(&mut self) {
        self.centro = Vec2::new(0.0, ALTURA_EN_COMBATE);
        self.pasar_a(Etapa::Retirada);
    }

    pub fn vida_restante(&self) -> f32 {
        if self.esta_en_combate() {
            self.vida_pendiente() as f32 / self.vida_total as f32
        } else {
            0.0
        }
    }

    pub fn tiempo_en_etapa(&self) -> f32 {
        self.tiempo_en_etapa
    }

    pub fn resplandores(&self, centro_de_camara: Vec2) -> Vec<Resplandor> {
        let camara = centro_de_camara.extend(0.0) + OJO_DE_LA_CAMARA;
        let forma = self.transformacion(centro_de_camara);
        luces_de_la_cosechadora(forma, self.tiempo_en_etapa, camara)
    }

    pub fn lejania(&self) -> f32 {
        1.0 - self.cercania()
    }

    pub fn transformacion(&self, centro_de_camara: Vec2) -> Mat4 {
        if self.etapa == Etapa::Succion {
            return self.transformacion_al_tragar();
        }
        let cercania = self.cercania();
        let lejos = LUGAR_LEJANO + centro_de_camara.extend(0.0);
        let cerca = self.centro.extend(PROFUNDIDAD_EN_COMBATE);
        let tamanio = TAMANIO_LEJANO + (TAMANIO_EN_COMBATE - TAMANIO_LEJANO) * cercania;
        let inclinacion = match self.etapa {
            Etapa::Retirada => INCLINACION_AL_RETIRARSE * (1.0 - cercania),
            _ => 0.0,
        };
        Mat4::from_translation(lejos.lerp(cerca, cercania))
            * Mat4::from_rotation_z(inclinacion)
            * Mat4::from_scale(Vec3::splat(tamanio))
    }

    fn cercania(&self) -> f32 {
        let suavizar = |avance: f32| avance * avance * (3.0 - 2.0 * avance);
        match self.etapa {
            Etapa::Lejana => 0.0,
            Etapa::Llegada => suavizar((self.tiempo_en_etapa / DURACION_DE_LLEGADA).min(1.0)),
            Etapa::Retirada => {
                1.0 - suavizar((self.tiempo_en_etapa / DURACION_DE_RETIRADA).min(1.0))
            }
            _ => 1.0,
        }
    }

    fn transformacion_al_tragar(&self) -> Mat4 {
        let avance = (self.tiempo_en_etapa / DURACION_DE_SUCCION).min(1.0);
        let suave = avance * avance * (3.0 - 2.0 * avance);
        let desde = self.centro.extend(PROFUNDIDAD_EN_COMBATE);
        let tamanio = TAMANIO_EN_COMBATE + (TAMANIO_AL_TRAGAR - TAMANIO_EN_COMBATE) * suave;
        Mat4::from_translation(desde.lerp(LUGAR_AL_TRAGAR, suave))
            * Mat4::from_scale(Vec3::splat(tamanio))
    }

    fn pasar_a(&mut self, etapa: Etapa) {
        self.etapa = etapa;
        self.tiempo_en_etapa = 0.0;
        self.espera_de_tiro = ESPERA_DEL_TAMBOR;
    }

    fn vida_pendiente(&self) -> u32 {
        self.vida_de_compuertas.iter().sum::<u32>() + self.vida_del_tambor
    }

    fn lugar_en_el_frente(&self, lugar: Vec2) -> Vec3 {
        (self.centro + lugar).extend(PROFUNDIDAD_EN_COMBATE + FRENTE)
    }

    fn casco_detiene(&self, punto: Vec3) -> bool {
        let desvio = (punto.truncate() - self.centro).abs();
        punto.z <= PROFUNDIDAD_EN_COMBATE + FRENTE
            && desvio.x <= MEDIO_CASCO.x
            && desvio.y <= MEDIO_CASCO.y
    }

    fn daniar(&mut self, indice: usize) -> Suceso {
        let (vida, siguiente) = match self.etapa {
            Etapa::Compuertas => (&mut self.vida_de_compuertas[indice], Etapa::Tambor),
            _ => (&mut self.vida_del_tambor, Etapa::Succion),
        };
        *vida = vida.saturating_sub(1);
        if *vida > 0 {
            return Suceso::ImpactoEnJefe;
        }
        let quedan_compuertas =
            self.etapa == Etapa::Compuertas && self.vida_de_compuertas.iter().any(|vida| *vida > 0);
        if !quedan_compuertas {
            self.pasar_a(siguiente);
        }
        if self.etapa == Etapa::Succion {
            Suceso::BocaAbierta
        } else {
            Suceso::PuntoDebilRoto
        }
    }

    fn acompaniar(&mut self, objetivo: Vec2, delta: f32) {
        let vaiven = (self.tiempo_en_etapa * RITMO_DEL_VAIVEN).sin() * AMPLITUD_DEL_VAIVEN;
        let destino = Vec2::new(objetivo.x * SEGUIMIENTO_LATERAL + vaiven, ALTURA_EN_COMBATE);
        self.centro = self.centro.lerp(destino, factor_de_suavizado(1.0, delta));
    }

    fn atacar(&mut self, delta: f32, blanco: Vec3, disparos: &mut Proyectiles) {
        self.espera_de_tiro -= delta;
        if self.espera_de_tiro > 0.0 {
            return;
        }
        match self.etapa {
            Etapa::Tambor => {
                self.espera_de_tiro = ESPERA_DEL_TAMBOR;
                lanzar_abanico(
                    disparos,
                    self.lugar_en_el_frente(TAMBOR),
                    blanco,
                    Vec3::X,
                    2,
                );
            }
            _ => self.espera_de_tiro = ESPERA_DEL_TAMBOR,
        }
    }
}

fn lanzar_abanico(disparos: &mut Proyectiles, origen: Vec3, blanco: Vec3, eje: Vec3, lados: i32) {
    let rumbo = (blanco - origen).normalize_or(Vec3::Z);
    for paso in -lados..=lados {
        let desviado = (rumbo + eje * APERTURA_DEL_ABANICO * paso as f32).normalize_or(Vec3::Z);
        disparos.lanzar(origen, desviado * VELOCIDAD_DEL_TIRO);
    }
}
