use glam::Vec3;

use crate::juego::armas::{Pieza, TipoDeCanion, TipoDeMisil};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Giro {
    DeFrente,
    Tumbado,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Helice {
    pub lugar: Vec3,
    pub diametro: f32,
    pub giro: Giro,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motor {
    pub lugar: Vec3,
    pub tamanio: f32,
    pub color: [f32; 3],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Planta {
    pub motores: &'static [Motor],
    pub puntas: [Vec3; 2],
    pub chimenea: Vec3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Asiento {
    pub lugar: Vec3,
    pub tamanio: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Montura {
    pub pieza: Pieza,
    pub lugares: &'static [Vec3],
    pub tamanio: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lanzadera {
    pub misil: TipoDeMisil,
    pub puestos: &'static [Vec3],
    pub recarga: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ficha {
    pub nombre: &'static str,
    pub oficio: &'static str,
    pub nivel: u32,
    pub precio: u32,
    pub modelo: &'static str,
    pub tamanio: f32,
    pub casco: u32,
    pub agilidad: f32,
    pub canion: TipoDeCanion,
    pub bocas: &'static [Vec3],
    pub montura: Option<Montura>,
    pub lanzaderas: &'static [Lanzadera],
    pub drones: u32,
    pub planta: Planta,
    pub helices: &'static [Helice],
    pub asiento: Option<Asiento>,
    pub puesto_de_brujula: Option<Vec3>,
}
