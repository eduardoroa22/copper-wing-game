use glam::Vec2;

use super::programa_de_verdeluz::{cruce, desde_atras};
use crate::juego::amenazas::Numero;
use crate::juego::coreografia::{EN_FILA, EN_HELICE, EN_TIJERA, EN_V, Lado};

pub const PASO_DEL_BAGRE: f32 = 86.0;

const A_RAS: Numero = cruce(
    Vec2::new(-75.0, -10.0),
    Vec2::new(75.0, -15.0),
    Vec2::ZERO,
    EN_FILA,
);
const SOBRE_LA_BOMBA: Numero = cruce(
    Vec2::new(75.0, 14.0),
    Vec2::new(-75.0, 2.0),
    Vec2::new(0.0, -10.0),
    EN_TIJERA,
);

pub const ESPEJOS: [(f32, Numero); 22] = [
    (0.6, Numero::Guia),
    (7.0, Numero::HileraDorada),
    (18.0, Numero::HileraDorada),
    (20.0, A_RAS),
    (28.0, Numero::HileraDorada),
    (30.0, Numero::Achicadora),
    (37.0, SOBRE_LA_BOMBA),
    (43.0, desde_atras(Lado::Izquierda, EN_V)),
    (50.0, Numero::HileraDorada),
    (54.0, Numero::Trasplantadora),
    (66.0, Numero::HileraDorada),
    (74.0, desde_atras(Lado::Derecha, EN_HELICE)),
    (80.0, A_RAS),
    (83.0, Numero::HileraDorada),
    (PASO_DEL_BAGRE, Numero::Bagre),
    (94.0, Numero::HileraDorada),
    (97.0, Numero::Achicadora),
    (103.0, SOBRE_LA_BOMBA),
    (108.0, Numero::Empacadora(Lado::Derecha)),
    (113.0, Numero::HileraDorada),
    (116.0, Numero::Trasplantadora),
    (130.0, Numero::HileraDorada),
];

pub const LAGUNA: [(f32, Numero); 9] = [
    (24.0, desde_atras(Lado::Derecha, EN_V)),
    (46.0, desde_atras(Lado::Izquierda, EN_HELICE)),
    (70.0, desde_atras(Lado::Derecha, EN_FILA)),
    (94.0, desde_atras(Lado::Izquierda, EN_V)),
    (118.0, desde_atras(Lado::Derecha, EN_HELICE)),
    (142.0, desde_atras(Lado::Izquierda, EN_FILA)),
    (166.0, desde_atras(Lado::Derecha, EN_V)),
    (190.0, desde_atras(Lado::Izquierda, EN_HELICE)),
    (214.0, desde_atras(Lado::Derecha, EN_FILA)),
];

pub const ESCLUSAS: [(f32, Numero); 12] = [
    (9.0, Numero::HileraDorada),
    (17.0, desde_atras(Lado::Derecha, EN_V)),
    (21.0, Numero::HileraDorada),
    (33.0, desde_atras(Lado::Izquierda, EN_HELICE)),
    (40.0, Numero::HileraDorada),
    (48.0, desde_atras(Lado::Derecha, EN_FILA)),
    (55.0, Numero::HileraDorada),
    (62.0, desde_atras(Lado::Izquierda, EN_V)),
    (70.0, Numero::HileraDorada),
    (76.0, desde_atras(Lado::Derecha, EN_HELICE)),
    (84.0, Numero::HileraDorada),
    (88.0, desde_atras(Lado::Izquierda, EN_V)),
];
