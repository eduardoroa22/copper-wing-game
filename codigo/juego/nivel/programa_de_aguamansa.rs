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

pub const ESPEJOS: [(f32, Numero); 13] = [
    (0.6, Numero::Guia),
    (20.0, A_RAS),
    (30.0, Numero::Achicadora),
    (37.0, SOBRE_LA_BOMBA),
    (43.0, desde_atras(Lado::Izquierda, EN_V)),
    (54.0, Numero::Trasplantadora),
    (74.0, desde_atras(Lado::Derecha, EN_HELICE)),
    (80.0, A_RAS),
    (PASO_DEL_BAGRE, Numero::Bagre),
    (97.0, Numero::Achicadora),
    (103.0, SOBRE_LA_BOMBA),
    (108.0, Numero::Empacadora(Lado::Derecha)),
    (116.0, Numero::Trasplantadora),
];

pub const ESCLUSAS: [(f32, Numero); 6] = [
    (17.0, desde_atras(Lado::Derecha, EN_V)),
    (33.0, desde_atras(Lado::Izquierda, EN_HELICE)),
    (48.0, desde_atras(Lado::Derecha, EN_FILA)),
    (62.0, desde_atras(Lado::Izquierda, EN_V)),
    (76.0, desde_atras(Lado::Derecha, EN_HELICE)),
    (88.0, desde_atras(Lado::Izquierda, EN_V)),
];
