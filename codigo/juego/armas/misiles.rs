use std::f32::consts::{FRAC_PI_3, TAU};

use glam::{Quat, Vec3};

use super::tipos::TipoDeMisil;
use crate::juego::amenazas::Blanco;
use crate::juego::arena::Traslado;
use crate::juego::carga::seguir;
use crate::utilidades::{Azar, girar_hacia};

const CAIDA: f32 = 0.16;
const RAPIDEZ_AL_CAER: f32 = 30.0;
const HUNDIMIENTO: f32 = 9.0;
const RITMO_DEL_VAIVEN: f32 = 2.6;
const PAUSA_DEL_RASTRO: f32 = 0.022;
const PUNTOS_DEL_RASTRO: usize = 22;
pub const VIDA_DEL_RASTRO: f32 = 0.6;
const ALCANCE_DEL_OLFATO: f32 = 240.0;
const DISTANCIA_DE_REPARTO: f32 = 46.0;
const EDAD_DE_REPARTO: f32 = 0.85;
const SEMILLAS_DEL_RACIMO: usize = 6;
const APERTURA_DEL_RACIMO: f32 = 0.55;

pub struct Reventon {
    pub tipo: TipoDeMisil,
    pub lugar: Vec3,
}

#[derive(Clone, Copy)]
pub struct Humareda {
    pub lugar: Vec3,
    pub edad: f32,
}

pub struct Misil {
    pub tipo: TipoDeMisil,
    pub lugar: Vec3,
    pub rumbo: Vec3,
    pub rapidez: f32,
    pub blanco: Option<Vec3>,
    pub edad: f32,
    pub rastro: Vec<Humareda>,
    fase: f32,
    hasta_el_rastro: f32,
}

impl Misil {
    pub fn encendido(&self) -> bool {
        self.edad >= CAIDA
    }

    fn volar(&mut self, blancos: &[Blanco], delta: f32) {
        self.edad += delta;
        self.blanco = self
            .blanco
            .and_then(|previo| seguir(previo, blancos, delta))
            .or_else(|| mas_caliente(self.lugar, self.rumbo, blancos, FRAC_PI_3))
            .map(|blanco| blanco.centro);
        if !self.encendido() {
            self.lugar += (self.rumbo * self.rapidez - Vec3::Y * HUNDIMIENTO) * delta;
            return;
        }
        let vuelo = self.tipo.vuelo();
        self.rapidez = (self.rapidez + vuelo.aceleracion * delta).min(vuelo.rapidez);
        if let Some(destino) = self.blanco {
            self.rumbo = girar_hacia(self.rumbo, destino - self.lugar, vuelo.giro * delta);
        }
        let lado = self.rumbo.cross(Vec3::Y).normalize_or(Vec3::X);
        let alto = lado.cross(self.rumbo);
        let (seno, coseno) = (self.fase + self.edad * RITMO_DEL_VAIVEN * TAU).sin_cos();
        let vaiven = (lado * coseno + alto * seno) * vuelo.vaiven;
        self.lugar += (self.rumbo * self.rapidez + vaiven) * delta;
        self.hasta_el_rastro -= delta;
        if self.hasta_el_rastro <= 0.0 {
            self.hasta_el_rastro = PAUSA_DEL_RASTRO;
            self.rastro.push(Humareda {
                lugar: self.lugar,
                edad: 0.0,
            });
            if self.rastro.len() > PUNTOS_DEL_RASTRO {
                self.rastro.remove(0);
            }
        }
    }

    fn revienta_con(&self, blancos: &[Blanco]) -> bool {
        let vuelo = self.tipo.vuelo();
        let toca = self.encendido()
            && blancos
                .iter()
                .any(|blanco| blanco.centro.distance(self.lugar) <= blanco.radio + vuelo.espoleta);
        toca || self.edad >= vuelo.vida
    }

    fn se_reparte(&self) -> bool {
        self.tipo == TipoDeMisil::Racimo
            && self.encendido()
            && (self.edad >= EDAD_DE_REPARTO
                || self
                    .blanco
                    .is_some_and(|blanco| blanco.distance(self.lugar) <= DISTANCIA_DE_REPARTO))
    }
}

pub struct Misiles {
    en_vuelo: Vec<Misil>,
    estelas: Vec<(TipoDeMisil, Vec<Humareda>)>,
    azar: Azar,
}

impl Default for Misiles {
    fn default() -> Self {
        Self {
            en_vuelo: Vec::new(),
            estelas: Vec::new(),
            azar: Azar::nuevo(9177),
        }
    }
}

impl Misiles {
    pub fn lanzar(&mut self, tipo: TipoDeMisil, lugar: Vec3, rumbo: Vec3, blanco: Option<Vec3>) {
        self.en_vuelo.push(Misil {
            tipo,
            lugar,
            rumbo: rumbo.normalize_or(Vec3::NEG_Z),
            rapidez: RAPIDEZ_AL_CAER,
            blanco,
            edad: 0.0,
            rastro: Vec::new(),
            fase: self.azar.entre(0.0, TAU),
            hasta_el_rastro: 0.0,
        });
    }

    pub fn actualizar(&mut self, blancos: &[Blanco], avance: f32, delta: f32) {
        let arrastre = Vec3::Z * avance * delta;
        for misil in &mut self.en_vuelo {
            misil.volar(blancos, delta);
            envejecer(&mut misil.rastro, arrastre, delta);
        }
        for (_, rastro) in &mut self.estelas {
            envejecer(rastro, arrastre, delta);
        }
        self.estelas.retain(|(_, rastro)| rastro.len() > 1);
        self.repartir_los_racimos(blancos);
    }

    pub fn reventar(&mut self, blancos: &[Blanco]) -> Vec<Reventon> {
        let mut reventones = Vec::new();
        let (caidos, vivos) = std::mem::take(&mut self.en_vuelo)
            .into_iter()
            .partition(|misil| misil.revienta_con(blancos));
        self.en_vuelo = vivos;
        let caidos: Vec<Misil> = caidos;
        for misil in caidos {
            reventones.push(Reventon {
                tipo: misil.tipo,
                lugar: misil.lugar,
            });
            self.estelas.push((misil.tipo, misil.rastro));
        }
        reventones
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for misil in &mut self.en_vuelo {
            misil.lugar = traslado.solidario(misil.lugar);
            misil.rumbo = traslado.girar(misil.rumbo);
            misil.blanco = misil.blanco.map(|blanco| traslado.solidario(blanco));
        }
        let propios = self.en_vuelo.iter_mut().map(|misil| &mut misil.rastro);
        let sueltos = self.estelas.iter_mut().map(|(_, rastro)| rastro);
        for humareda in propios.chain(sueltos).flatten() {
            humareda.lugar = traslado.fijo(humareda.lugar);
        }
    }

    pub fn en_vuelo(&self) -> &[Misil] {
        &self.en_vuelo
    }

    pub fn rastros(&self) -> impl Iterator<Item = (TipoDeMisil, &[Humareda])> + '_ {
        let propios = self
            .en_vuelo
            .iter()
            .map(|misil| (misil.tipo, misil.rastro.as_slice()));
        let sueltos = self
            .estelas
            .iter()
            .map(|(tipo, rastro)| (*tipo, rastro.as_slice()));
        propios.chain(sueltos)
    }

    fn repartir_los_racimos(&mut self, blancos: &[Blanco]) {
        let (abiertos, enteros): (Vec<Misil>, Vec<Misil>) = std::mem::take(&mut self.en_vuelo)
            .into_iter()
            .partition(Misil::se_reparte);
        self.en_vuelo = enteros;
        for racimo in abiertos {
            let presas = mas_calientes(
                racimo.lugar,
                racimo.rumbo,
                blancos,
                FRAC_PI_3,
                SEMILLAS_DEL_RACIMO,
            );
            for numero in 0..SEMILLAS_DEL_RACIMO {
                let giro = numero as f32 / SEMILLAS_DEL_RACIMO as f32 * TAU;
                let lado = racimo.rumbo.cross(Vec3::Y).normalize_or(Vec3::X);
                let apertura = Quat::from_axis_angle(racimo.rumbo, giro)
                    * Quat::from_axis_angle(lado, APERTURA_DEL_RACIMO);
                let presa = (!presas.is_empty()).then(|| presas[numero % presas.len()].centro);
                self.lanzar(
                    TipoDeMisil::Semilla,
                    racimo.lugar,
                    apertura * racimo.rumbo,
                    presa,
                );
                if let Some(semilla) = self.en_vuelo.last_mut() {
                    semilla.edad = CAIDA;
                    semilla.rapidez = racimo.rapidez * 0.6;
                }
            }
            self.estelas.push((racimo.tipo, racimo.rastro));
        }
    }
}

pub fn mas_calientes(
    desde: Vec3,
    rumbo: Vec3,
    blancos: &[Blanco],
    semiangulo: f32,
    cuantos: usize,
) -> Vec<Blanco> {
    let mut presas: Vec<(f32, Blanco)> = blancos
        .iter()
        .filter_map(|blanco| {
            calor_de(desde, rumbo, blanco, semiangulo).map(|calor| (calor, *blanco))
        })
        .collect();
    presas.sort_by(|uno, otro| otro.0.total_cmp(&uno.0));
    presas
        .into_iter()
        .take(cuantos)
        .map(|(_, blanco)| blanco)
        .collect()
}

fn mas_caliente(desde: Vec3, rumbo: Vec3, blancos: &[Blanco], semiangulo: f32) -> Option<Blanco> {
    mas_calientes(desde, rumbo, blancos, semiangulo, 1).pop()
}

fn calor_de(desde: Vec3, rumbo: Vec3, blanco: &Blanco, semiangulo: f32) -> Option<f32> {
    let hacia = blanco.centro - desde;
    let distancia = hacia.length();
    if distancia > ALCANCE_DEL_OLFATO || distancia < 4.0 {
        return None;
    }
    let angulo = rumbo.angle_between(hacia);
    if angulo > semiangulo {
        return None;
    }
    let motor = 1.0 + blanco.radio.min(6.0) * 0.25 + blanco.velocidad.length().min(80.0) * 0.006;
    Some(motor * (1.0 - 0.7 * angulo / semiangulo) / (1.0 + distancia / 130.0))
}

fn envejecer(rastro: &mut Vec<Humareda>, arrastre: Vec3, delta: f32) {
    for humareda in rastro.iter_mut() {
        humareda.edad += delta;
        humareda.lugar += arrastre;
    }
    rastro.retain(|humareda| humareda.edad < VIDA_DEL_RASTRO && humareda.lugar.z < 2.0);
}
