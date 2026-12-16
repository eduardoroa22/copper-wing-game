use glam::{Mat4, Vec3};

use super::pilotaje::{ALTURA_MAXIMA, ALTURA_MINIMA, INICIO_DEL_VIRAJE};
use super::presa::Presa;
use crate::juego::coreografia::Actitud;
use crate::juego::enjambre::CUERPO_DEL_SEGADOR;
use crate::utilidades::{Azar, girar_hacia};

const RAPIDEZ: f32 = 60.0;
const GIRO_POR_SEGUNDO: f32 = 1.5;
const DISTANCIA_DE_ROTURA: f32 = 62.0;
const ROTURA_MINIMA: f32 = 2.0;
const ROTURA_MAXIMA: f32 = 3.4;
const DESVIO_AL_PASAR: f32 = 11.0;
const SEPARACION: f32 = 8.0;
const FUERZA_DE_SEPARACION: f32 = 0.6;
const ESPERA_MINIMA: f32 = 1.2;
const ESPERA_MAXIMA: f32 = 2.6;
const VELOCIDAD_DEL_TIRO: f32 = 115.0;
const PUNTERIA_MINIMA: f32 = 0.9;
const DISTANCIA_ENTRE_PUESTOS: f32 = 8.5;
const ALCANCE_DEL_AVISO: f32 = 120.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Estado {
    Acecha,
    Rompe { hacia: Vec3, restante: f32 },
}

pub struct Cazador {
    lugar: Vec3,
    rumbo: Vec3,
    estado: Estado,
    lado: f32,
    espera_de_tiro: f32,
    actitud: Actitud,
}

#[derive(Default)]
pub struct Cazadores {
    lista: Vec<Cazador>,
}

impl Cazadores {
    pub fn soltar_escuadra(&mut self, centro: Vec3, presa: Vec3, cantidad: usize, azar: &mut Azar) {
        let rumbo = (presa - centro).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let lateral = rumbo.cross(Vec3::Y);
        for puesto in 0..cantidad {
            let lado = if puesto % 2 == 0 { 1.0 } else { -1.0 };
            let fila = puesto.div_ceil(2) as f32;
            let desvio = (lateral * lado - rumbo * 0.7) * fila * DISTANCIA_ENTRE_PUESTOS;
            self.lista.push(Cazador {
                lugar: centro + desvio,
                rumbo,
                estado: Estado::Acecha,
                lado,
                espera_de_tiro: azar.entre(1.0, ESPERA_MAXIMA),
                actitud: Actitud::hacia(rumbo),
            });
        }
    }

    pub fn actualizar(&mut self, presa: &mut Presa, azar: &mut Azar, delta: f32) {
        let lugares: Vec<Vec3> = self.lista.iter().map(|cazador| cazador.lugar).collect();
        for (indice, cazador) in self.lista.iter_mut().enumerate() {
            if presa.esta_atrapado(cazador.lugar) {
                continue;
            }
            let separacion = separarse(&lugares, indice);
            cazador.volar(presa, separacion, azar, delta);
            cazador.tirar(presa, azar, delta);
        }
    }

    pub fn derribar_en(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let alcance = CUERPO_DEL_SEGADOR.radio + radio;
        let indice = self
            .lista
            .iter()
            .position(|cazador| cazador.lugar.distance(punto) <= alcance)?;
        Some(self.lista.swap_remove(indice).lugar)
    }

    pub fn apartar(&mut self, salida: impl Fn(Vec3) -> Option<Vec3>) {
        for cazador in &mut self.lista {
            if let Some(empuje) = salida(cazador.lugar) {
                cazador.lugar += empuje;
                cazador.rumbo = (cazador.rumbo + empuje.normalize_or(Vec3::Y) * 0.2)
                    .normalize_or(cazador.rumbo);
            }
        }
    }

    pub fn cuantos(&self) -> usize {
        self.lista.len()
    }

    pub fn lugares(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.lista.iter().map(|cazador| cazador.lugar)
    }

    pub fn movimientos(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.lista
            .iter()
            .map(|cazador| (cazador.lugar, cazador.rumbo * RAPIDEZ))
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lista.iter().map(|cazador| {
            Mat4::from_scale_rotation_translation(
                Vec3::splat(CUERPO_DEL_SEGADOR.tamanio),
                cazador.actitud.rotacion(),
                cazador.lugar,
            )
        })
    }

    pub fn acechando_por_detras(&self, nave: Vec3, rumbo_de_la_nave: Vec3) -> Option<Vec3> {
        self.lista
            .iter()
            .filter(|cazador| cazador.estado == Estado::Acecha)
            .map(|cazador| cazador.lugar)
            .filter(|lugar| {
                let hacia = *lugar - nave;
                rumbo_de_la_nave.dot(hacia) < 0.0 && hacia.length() < ALCANCE_DEL_AVISO
            })
            .min_by(|uno, otro| uno.distance(nave).total_cmp(&otro.distance(nave)))
    }
}

impl Cazador {
    fn volar(&mut self, presa: &Presa, separacion: Vec3, azar: &mut Azar, delta: f32) {
        let hacia_la_presa = presa.lugar - self.lugar;
        let distancia = hacia_la_presa.length();
        let deseado = match &mut self.estado {
            Estado::Acecha => {
                let lateral = hacia_la_presa.cross(Vec3::Y).normalize_or(Vec3::X);
                if distancia < DISTANCIA_DE_ROTURA {
                    let hacia = self.rumbo * 0.7 + lateral * self.lado * 0.6 + Vec3::Y * 0.2;
                    self.estado = Estado::Rompe {
                        hacia,
                        restante: azar.entre(ROTURA_MINIMA, ROTURA_MAXIMA),
                    };
                }
                hacia_la_presa + lateral * self.lado * DESVIO_AL_PASAR
            }
            Estado::Rompe { hacia, restante } => {
                *restante -= delta;
                let rumbo = *hacia;
                if *restante <= 0.0 {
                    self.estado = Estado::Acecha;
                    self.lado = -self.lado;
                }
                rumbo
            }
        };
        let deseado = deseado.normalize_or(self.rumbo) + separacion;
        let deseado = self.dentro_del_cerco(deseado);
        self.rumbo = girar_hacia(self.rumbo, deseado, GIRO_POR_SEGUNDO * delta);
        self.lugar += self.rumbo * RAPIDEZ * delta;
        self.actitud.seguir(self.rumbo, 0.0, delta);
    }

    fn dentro_del_cerco(&self, deseado: Vec3) -> Vec3 {
        let plano = self.lugar.with_y(0.0);
        let afuera = (plano.length() - INICIO_DEL_VIRAJE).max(0.0) / INICIO_DEL_VIRAJE;
        let mut corregido = deseado - plano.normalize_or(Vec3::ZERO) * afuera * 4.0;
        if self.lugar.y < ALTURA_MINIMA {
            corregido.y = corregido.y.max(0.3);
        }
        if self.lugar.y > ALTURA_MAXIMA {
            corregido.y = corregido.y.min(-0.3);
        }
        corregido
    }

    fn tirar(&mut self, presa: &mut Presa, azar: &mut Azar, delta: f32) {
        self.espera_de_tiro -= delta;
        let hacia = (presa.lugar - self.lugar).normalize_or(self.rumbo);
        let apunta = self.rumbo.dot(hacia) > PUNTERIA_MINIMA;
        if self.espera_de_tiro <= 0.0 && apunta && presa.ve(self.lugar) {
            self.espera_de_tiro = azar.entre(ESPERA_MINIMA, ESPERA_MAXIMA);
            presa.tirar_desde(self.lugar, VELOCIDAD_DEL_TIRO);
        }
    }
}

fn separarse(lugares: &[Vec3], indice: usize) -> Vec3 {
    let propio = lugares[indice];
    lugares
        .iter()
        .enumerate()
        .filter(|(otro, lugar)| *otro != indice && lugar.distance(propio) < SEPARACION)
        .map(|(_, lugar)| (propio - *lugar).normalize_or(Vec3::Y) * FUERZA_DE_SEPARACION)
        .sum()
}
