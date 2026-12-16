mod compuerta;
mod muros;
#[cfg(test)]
mod pruebas;
mod vista;

pub use self::vista::componer_las_esclusas;

use glam::{Vec2, Vec3};

use self::compuerta::{Compuerta, Paso, RADIO_DE_LA_RUEDA};
use super::amenazas::{Baja, Blanco};
use super::sucesos::Suceso;
use crate::utilidades::Azar;

const NIVEL_ALTO: f32 = -12.0;
const NIVEL_BAJO: f32 = -31.0;
const ENTRADA: f32 = -620.0;
const SEPARACION: f32 = 430.0;
const PRIMERA_COMPUERTA: f32 = 260.0;
const LIMITE_TRASERO: f32 = 24.0;
const PRIMERA_CON_VAIVEN: usize = 7;
const COLUMNA_MAXIMA: f32 = 15.0;
const DISTANCIA_DE_TIRO: f32 = -330.0;
const SEMILLA: u32 = 4242;

const ORDEN: [Paso; 16] = [
    Paso::PorArriba,
    Paso::PorAbajo,
    Paso::PorArriba,
    Paso::PorArriba,
    Paso::PorAbajo,
    Paso::PorArriba,
    Paso::PorAbajo,
    Paso::PorAbajo,
    Paso::PorArriba,
    Paso::PorAbajo,
    Paso::PorArriba,
    Paso::PorAbajo,
    Paso::PorAbajo,
    Paso::PorArriba,
    Paso::PorAbajo,
    Paso::PorArriba,
];

pub struct Esclusas {
    boca: f32,
    fondo: f32,
    proxima: f32,
    puestas: usize,
    compuertas: Vec<Compuerta>,
    nivel: f32,
    azar: Azar,
}

impl Esclusas {
    pub fn a_lo_lejos() -> Self {
        Self::con_la_boca_en(ENTRADA)
    }

    pub fn ya_dentro() -> Self {
        Self::con_la_boca_en(LIMITE_TRASERO)
    }

    fn con_la_boca_en(boca: f32) -> Self {
        let proxima = boca - PRIMERA_COMPUERTA;
        Self {
            boca,
            fondo: proxima - SEPARACION * (ORDEN.len() as f32 - 0.4),
            proxima,
            puestas: 0,
            compuertas: Vec::new(),
            nivel: super::arrozal::NIVEL_DEL_AGUA,
            azar: Azar::nuevo(SEMILLA),
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        let paso = velocidad_de_avance * delta;
        self.boca += paso;
        self.fondo += paso;
        self.proxima += paso;
        for compuerta in &mut self.compuertas {
            compuerta.actualizar(paso, delta);
        }
        self.compuertas
            .retain(|compuerta| compuerta.lejania <= LIMITE_TRASERO);
        while self.proxima >= ENTRADA && self.puestas < ORDEN.len() {
            self.compuertas.push(Compuerta::nueva(
                self.proxima,
                ORDEN[self.puestas],
                self.puestas >= PRIMERA_CON_VAIVEN && self.puestas.is_multiple_of(2),
                self.azar.entre(-COLUMNA_MAXIMA, COLUMNA_MAXIMA),
            ));
            self.puestas += 1;
            self.proxima -= SEPARACION;
        }
        let delante = self
            .compuertas
            .iter()
            .filter(|compuerta| compuerta.lejania < 0.0)
            .max_by(|una, otra| una.lejania.total_cmp(&otra.lejania));
        self.nivel = match delante.map(|compuerta| compuerta.paso) {
            Some(Paso::PorArriba) if self.boca > -SEPARACION => NIVEL_ALTO,
            Some(Paso::PorAbajo) if self.boca > -SEPARACION => NIVEL_BAJO,
            _ => super::arrozal::NIVEL_DEL_AGUA,
        };
    }

    pub fn nivel_del_agua(&self) -> f32 {
        self.nivel
    }

    pub fn boca(&self) -> f32 {
        self.boca
    }

    pub fn detiene(&self, punto: Vec3) -> bool {
        self.compuertas
            .iter()
            .any(|compuerta| compuerta.detiene(punto))
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let alcance = RADIO_DE_LA_RUEDA + radio;
        let compuerta = self.compuertas.iter_mut().find(|compuerta| {
            !compuerta.esta_abierta() && compuerta.rueda().distance(punto) <= alcance
        })?;
        let suceso = if compuerta.girar_la_rueda() {
            Suceso::EsclusaAbierta
        } else {
            Suceso::ImpactoEnEnemigo
        };
        Some(Baja {
            lugar: compuerta.rueda(),
            suceso,
        })
    }

    pub fn chocar_con(&mut self, nave: Vec2, radio: f32) -> Option<Vec3> {
        self.compuertas
            .iter_mut()
            .find_map(|compuerta| compuerta.chocar_con(nave, radio))
    }

    pub fn blancos(&self, avance: f32) -> impl Iterator<Item = Blanco> + '_ {
        self.compuertas
            .iter()
            .filter(|compuerta| !compuerta.esta_abierta() && compuerta.lejania > DISTANCIA_DE_TIRO)
            .map(move |compuerta| Blanco {
                centro: compuerta.rueda(),
                velocidad: Vec3::Z * avance,
                radio: RADIO_DE_LA_RUEDA,
            })
    }

    #[cfg(test)]
    pub fn altura_segura(&self, vista: f32) -> Option<(f32, f32)> {
        const HOLGURA: f32 = 8.0;
        self.compuertas
            .iter()
            .filter(|compuerta| compuerta.lejania < 2.0 && compuerta.lejania > vista)
            .max_by(|una, otra| una.lejania.total_cmp(&otra.lejania))
            .map(|compuerta| {
                let sentido = compuerta.paso.sentido();
                (compuerta.borde() + sentido * HOLGURA, sentido)
            })
    }

    #[cfg(test)]
    pub fn termino(&self) -> bool {
        self.puestas == ORDEN.len() && self.compuertas.is_empty()
    }
}
