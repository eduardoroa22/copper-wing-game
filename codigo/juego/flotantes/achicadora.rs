use std::f32::consts::TAU;

use glam::Vec3;

use super::marcha::{Marcha, Plan};
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::piezas::{
    DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello,
};
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::{Trampa, atrapa};
use crate::motor::Resplandor;

pub const VIDA: u32 = 14;
pub const METROS_QUE_ACHICA: f32 = 11.0;
const TAMANIO: f32 = 26.0;
const RADIO: f32 = 8.0;
const PLAN: Plan = Plan {
    puesto: -150.0,
    permanencia: 16.0,
    amplitud: 4.0,
    ritmo: 0.5,
    calado: 6.0,
    base: -9.4,
};
const PAUSA_ENTRE_GOLPES: f32 = 3.0;
const COLUMNA_MAXIMA: f32 = 20.0;
const COLUMNA_MINIMA: f32 = 11.0;
const BRAZOS_DEL_REMOLINO: usize = 3;
const MOTAS_POR_BRAZO: usize = 7;
const RADIO_DEL_REMOLINO: f32 = 21.0;
const GIRO_DEL_REMOLINO: f32 = 1.1;
const COLOR_DEL_REMOLINO: [f32; 4] = [0.42, 0.56, 0.54, 0.34];
const GOTAS_DEL_VERTIDO: usize = 12;
const COLOR_DEL_VERTIDO: [f32; 4] = [0.5, 0.62, 0.6, 0.4];
const BOCA_DEL_TUBO: Vec3 = Vec3::new(7.0, 8.3, 0.0);

pub struct Achicadora {
    marcha: Marcha,
    vida: u32,
    destello: f32,
    reloj: f32,
    hasta_el_golpe: f32,
    lado: f32,
}

impl Achicadora {
    pub fn nueva(objetivo: f32, nivel: f32) -> Self {
        let lado = if objetivo > 0.0 { -1.0 } else { 1.0 };
        let columna = objetivo.abs().clamp(COLUMNA_MINIMA, COLUMNA_MAXIMA) * lado;
        Self {
            marcha: Marcha::nueva(PLAN, columna, nivel),
            vida: VIDA,
            destello: 0.0,
            reloj: 0.0,
            hasta_el_golpe: 0.0,
            lado,
        }
    }

    pub fn actualizar(&mut self, nivel: f32, delta: f32, trampa: Option<Trampa>) -> bool {
        apagar_destello(&mut self.destello, delta);
        self.reloj += delta;
        if !atrapa(trampa, self.marcha.lugar()) {
            self.marcha.actualizar(nivel, delta);
        }
        self.hasta_el_golpe -= delta;
        let golpea = self.bombea() && self.hasta_el_golpe <= 0.0;
        if golpea {
            self.hasta_el_golpe = PAUSA_ENTRE_GOLPES;
        }
        golpea
    }

    pub fn bombea(&self) -> bool {
        self.marcha.trabaja()
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if self.marcha.lugar().distance(punto) > RADIO + radio {
            return None;
        }
        self.vida = self.vida.saturating_sub(1);
        self.destello = DURACION_DEL_DESTELLO;
        Some(if self.esta_rota() {
            Baja {
                lugar: self.marcha.lugar(),
                suceso: Suceso::AchicadoraRota,
            }
        } else {
            Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            }
        })
    }

    pub fn esta_rota(&self) -> bool {
        self.vida == 0
    }

    pub fn termino(&self) -> bool {
        self.esta_rota() || self.marcha.ya_no_esta()
    }

    pub fn blanco(&self) -> Blanco {
        Blanco {
            centro: self.marcha.lugar(),
            velocidad: self.marcha.velocidad(),
            radio: RADIO,
        }
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        let giro = if self.lado > 0.0 { 0.0 } else { TAU * 0.5 };
        piezas.push((
            Pieza::Achicadora,
            self.marcha.forma(TAMANIO, giro),
            fuerza_del_destello(self.destello),
        ));
    }

    pub fn brillos(&self, nivel: f32) -> Vec<Resplandor> {
        if !self.bombea() {
            return Vec::new();
        }
        let centro = self.marcha.lugar().with_y(nivel + 0.15);
        let mut brillos = Vec::new();
        for mota in 0..BRAZOS_DEL_REMOLINO * MOTAS_POR_BRAZO {
            let brazo = (mota % BRAZOS_DEL_REMOLINO) as f32 / BRAZOS_DEL_REMOLINO as f32;
            let puesto = (mota / BRAZOS_DEL_REMOLINO) as f32 / MOTAS_POR_BRAZO as f32;
            let cercania = (puesto + self.reloj * 0.35).fract();
            let distancia = RADIO_DEL_REMOLINO * (1.0 - cercania) + 5.0;
            let angulo = (brazo + cercania * 0.6) * TAU + self.reloj * GIRO_DEL_REMOLINO;
            let rumbo = Vec3::new(angulo.cos(), 0.0, angulo.sin());
            let tangente = Vec3::new(-rumbo.z, 0.0, rumbo.x);
            brillos.push(
                Resplandor::redondo(centro + rumbo * distancia, 1.5, COLOR_DEL_REMOLINO)
                    .alargado(tangente * 3.4)
                    .en_el_suelo()
                    .atenuado((cercania * 6.0).min(1.0)),
            );
        }
        let boca = self.marcha.lugar() + BOCA_DEL_TUBO * Vec3::new(self.lado, 1.0, 1.0);
        for gota in 0..GOTAS_DEL_VERTIDO {
            let edad = (gota as f32 / GOTAS_DEL_VERTIDO as f32 + self.reloj * 1.3).fract();
            let subida = 9.0 * edad - 34.0 * edad * edad;
            let caida = Vec3::new(self.lado * 20.0 * edad, subida, 0.0);
            let estela = Vec3::new(self.lado * 1.2, 0.5 - 3.4 * edad, 0.0);
            brillos.push(
                Resplandor::redondo(boca + caida, 1.1 + 1.3 * edad, COLOR_DEL_VERTIDO)
                    .alargado(estela),
            );
        }
        brillos
    }
}
