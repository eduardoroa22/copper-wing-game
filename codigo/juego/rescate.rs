use std::f32::consts::PI;

use glam::{Mat4, Quat, Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::enjambre::CUERPO_DEL_SEGADOR;
use super::garza::{Garza, GestoDelPiloto};
use super::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::factor_de_suavizado;

const TAMANIO_DE_CERCA: f32 = 4.4;
const TAMANIO_DE_LEJOS: f32 = 9.5;
const CHARLA: std::ops::Range<f32> = 0.3..5.2;
const RITMO_DEL_FALLO: f32 = 11.0;
const ENTRADA: Vec3 = Vec3::new(-20.0, 10.0, 26.0);
const PUESTO_DE_HUIDA: Vec3 = Vec3::new(0.0, 4.0, -64.0);
const VAIVEN: Vec2 = Vec2::new(15.0, 6.0);
const RITMO: Vec2 = Vec2::new(0.9, 1.3);
const PUESTO_DE_ALA: Vec3 = Vec3::new(7.5, 2.4, -12.0);
const ZONA: Vec2 = Vec2::new(30.0, 17.0);
const SALIDA: Vec3 = Vec3::new(170.0, 60.0, -190.0);
const RETIRADA: Vec3 = Vec3::new(-90.0, -10.0, -220.0);
const PERSEGUIDORES: [Vec3; 3] = [
    Vec3::new(0.0, 5.0, 17.0),
    Vec3::new(-8.0, -1.5, 22.0),
    Vec3::new(8.0, -1.5, 22.0),
];
const VIDA_DEL_PERSEGUIDOR: u32 = 4;
const DEMORA_DE_LA_PERSECUCION: f32 = 1.2;
const PRIMER_GOLPE: f32 = 4.0;
const DESGASTE_POR_PERSEGUIDOR: f32 = 0.024;
const DURACION_MAXIMA: f32 = 25.0;
const DURACION_DE_LA_COMPANIA: f32 = 10.0;
const DURACION_DE_LA_SALIDA: f32 = 4.0;
const RITMO_DEL_TIRO: f32 = 2.6;
const COLOR_DEL_TIRO: [f32; 4] = [1.6, 0.2, 0.08, 0.6];
const COLOR_DEL_HUMO: [f32; 4] = [0.1, 0.09, 0.09, 0.45];
const BOCANADAS: usize = 7;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Ausente,
    Perseguido,
    Acompania,
    SeVa { a_salvo: bool },
}

struct Perseguidor {
    lugar: Vec3,
    puesto: Vec3,
    vida: u32,
}

pub struct Rescate {
    estado: Estado,
    tiempo: f32,
    casco: f32,
    lugar: Vec3,
    inclinacion: f32,
    perseguidores: Vec<Perseguidor>,
    garza: Garza,
}

impl Default for Rescate {
    fn default() -> Self {
        Self {
            estado: Estado::Ausente,
            tiempo: 0.0,
            casco: 1.0,
            lugar: ENTRADA,
            inclinacion: 0.0,
            perseguidores: Vec::new(),
            garza: Garza::default(),
        }
    }
}

impl Rescate {
    pub fn empezar(&mut self) {
        *self = Self {
            estado: Estado::Perseguido,
            perseguidores: PERSEGUIDORES
                .into_iter()
                .map(|puesto| Perseguidor {
                    lugar: ENTRADA + puesto,
                    puesto,
                    vida: VIDA_DEL_PERSEGUIDOR,
                })
                .collect(),
            ..Self::default()
        };
    }

    pub fn empezar_sin_perseguidores(&mut self) {
        self.empezar();
        self.perseguidores.clear();
    }

    pub fn actualizar(&mut self, delta: f32, nave: Vec2, sucesos: &mut Vec<Suceso>) {
        if self.estado == Estado::Ausente {
            return;
        }
        self.tiempo += delta;
        let antes = self.lugar;
        let (destino, agilidad) = self.destino(nave);
        self.lugar = self
            .lugar
            .lerp(destino, factor_de_suavizado(agilidad, delta));
        let lateral = (self.lugar.x - antes.x) / delta.max(1e-4);
        self.inclinacion += (-lateral * 0.03 - self.inclinacion) * factor_de_suavizado(4.0, delta);
        match self.estado {
            Estado::Perseguido => self.sufrir_la_persecucion(delta, sucesos),
            Estado::Acompania if self.tiempo >= DURACION_DE_LA_COMPANIA => {
                self.pasar_a(Estado::SeVa { a_salvo: true });
                sucesos.push(Suceso::MateoSeDespide);
            }
            Estado::SeVa { .. } if self.tiempo >= DURACION_DE_LA_SALIDA => {
                self.pasar_a(Estado::Ausente);
            }
            _ => {}
        }
        self.garza
            .actualizar(self.gesto_de_mateo(), self.empuje(), delta);
        if matches!(self.estado, Estado::SeVa { a_salvo: false }) {
            for perseguidor in &mut self.perseguidores {
                perseguidor.lugar += Vec3::new(0.0, 45.0, -60.0) * delta;
            }
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if self.estado != Estado::Perseguido {
            return None;
        }
        let alcance = CUERPO_DEL_SEGADOR.radio + radio;
        let indice = self
            .perseguidores
            .iter()
            .position(|perseguidor| perseguidor.lugar.distance(punto) <= alcance)?;
        let perseguidor = &mut self.perseguidores[indice];
        perseguidor.vida = perseguidor.vida.saturating_sub(1);
        if perseguidor.vida > 0 {
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.perseguidores.swap_remove(indice).lugar,
            suceso: Suceso::SegadorDerribado,
        })
    }

    pub fn esta_en_curso(&self) -> bool {
        self.estado == Estado::Perseguido
    }

    pub fn casco(&self) -> f32 {
        if self.esta_en_curso() {
            self.casco
        } else {
            0.0
        }
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        let cuantos = if self.esta_en_curso() {
            self.perseguidores.len()
        } else {
            0
        };
        self.perseguidores
            .iter()
            .take(cuantos)
            .map(|perseguidor| Blanco {
                centro: perseguidor.lugar,
                velocidad: Vec3::ZERO,
                radio: CUERPO_DEL_SEGADOR.radio,
            })
    }

    pub fn nave(&self) -> Option<Mat4> {
        let lejania = (self.lugar.z / PUESTO_DE_HUIDA.z).clamp(0.0, 1.0);
        let tamanio = TAMANIO_DE_CERCA + (TAMANIO_DE_LEJOS - TAMANIO_DE_CERCA) * lejania;
        (self.estado != Estado::Ausente).then(|| {
            Mat4::from_translation(self.lugar)
                * Mat4::from_rotation_z(self.inclinacion.clamp(-0.6, 0.6))
                * Mat4::from_rotation_x(self.garza.cabeceo())
                * Mat4::from_rotation_y(PI)
                * Mat4::from_scale(Vec3::splat(tamanio))
        })
    }

    pub fn garza(&self) -> &Garza {
        &self.garza
    }

    fn gesto_de_mateo(&self) -> GestoDelPiloto {
        match self.estado {
            Estado::Acompania if CHARLA.contains(&self.tiempo) => GestoDelPiloto::Hablar,
            Estado::SeVa { a_salvo: true } => GestoDelPiloto::Despedirse,
            _ => GestoDelPiloto::Conducir,
        }
    }

    fn empuje(&self) -> f32 {
        match self.estado {
            Estado::Perseguido => 0.85,
            Estado::SeVa { a_salvo: true } => 1.0,
            Estado::SeVa { a_salvo: false } => 0.3 + 0.25 * (self.tiempo * RITMO_DEL_FALLO).sin(),
            _ => 0.5,
        }
    }

    pub fn segadores(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.perseguidores.iter().map(|perseguidor| {
            Mat4::from_scale_rotation_translation(
                Vec3::splat(CUERPO_DEL_SEGADOR.tamanio),
                Quat::from_rotation_y(PI) * Quat::from_rotation_z(self.inclinacion),
                perseguidor.lugar,
            )
        })
    }

    pub fn brillos(&self) -> Vec<Resplandor> {
        let mut brillos = Vec::new();
        if self.esta_en_curso() && self.tiempo > PRIMER_GOLPE {
            for (indice, perseguidor) in self.perseguidores.iter().enumerate() {
                let avance = (self.tiempo * RITMO_DEL_TIRO + indice as f32 * 0.37).fract();
                let camino = self.lugar - perseguidor.lugar;
                brillos.push(
                    Resplandor::redondo(perseguidor.lugar + camino * avance, 0.7, COLOR_DEL_TIRO)
                        .alargado(camino.normalize_or(Vec3::NEG_Z) * 2.2),
                );
            }
        }
        let danio = 1.0 - self.casco;
        if self.estado != Estado::Ausente && danio > 0.35 {
            for bocanada in 0..BOCANADAS {
                let edad = (self.tiempo * 1.4 + bocanada as f32 / BOCANADAS as f32).fract();
                let lugar = self.lugar + Vec3::new(0.0, 1.5 + edad * 2.0, 3.0 + edad * 16.0);
                brillos.push(
                    Resplandor::redondo(lugar, 1.0 + 2.6 * edad, COLOR_DEL_HUMO)
                        .atenuado((1.0 - edad) * danio),
                );
            }
        }
        brillos
    }

    fn pasar_a(&mut self, estado: Estado) {
        self.estado = estado;
        self.tiempo = 0.0;
    }

    fn destino(&self, nave: Vec2) -> (Vec3, f32) {
        match self.estado {
            Estado::Perseguido => {
                let fase = RITMO * self.tiempo;
                let vaiven = Vec2::new(fase.x.sin(), fase.y.cos()) * VAIVEN;
                (PUESTO_DE_HUIDA + vaiven.extend(0.0), 1.7)
            }
            Estado::SeVa { a_salvo: true } => (SALIDA, 0.8),
            Estado::SeVa { a_salvo: false } => (RETIRADA, 0.8),
            _ => {
                let lado = if nave.x > 14.0 { -1.0 } else { 1.0 };
                let puesto = nave.extend(0.0) + PUESTO_DE_ALA * Vec3::new(lado, 1.0, 1.0);
                let plano = puesto.truncate().clamp(-ZONA, ZONA);
                (plano.extend(puesto.z), 2.6)
            }
        }
    }

    fn sufrir_la_persecucion(&mut self, delta: f32, sucesos: &mut Vec<Suceso>) {
        let suavizado = factor_de_suavizado(1.0 / DEMORA_DE_LA_PERSECUCION * 2.2, delta);
        for perseguidor in &mut self.perseguidores {
            let puesto = self.lugar + perseguidor.puesto;
            perseguidor.lugar = perseguidor.lugar.lerp(puesto, suavizado);
        }
        if self.tiempo > PRIMER_GOLPE {
            let cuantos = self.perseguidores.len() as f32;
            self.casco = (self.casco - DESGASTE_POR_PERSEGUIDOR * cuantos * delta).max(0.0);
        }
        if self.perseguidores.is_empty() {
            self.pasar_a(Estado::Acompania);
            sucesos.push(Suceso::MateoSalvado);
        } else if self.casco <= 0.0 || self.tiempo >= DURACION_MAXIMA {
            self.pasar_a(Estado::SeVa { a_salvo: false });
            sucesos.push(Suceso::MateoSeRetira);
        }
    }
}

#[cfg(test)]
#[path = "pruebas_del_rescate.rs"]
mod pruebas;
