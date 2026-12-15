use super::guion::{Frase, brujula_con, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeRo::Decidida;

pub const HAZ: [Frase; 1] = [brujula_con(
    0.0,
    Roja,
    "Los ojos marcan una línea roja 1,1 segundos antes de disparar. Sal de la línea.",
)];

pub const TAMBOR: [Frase; 2] = [
    brujula_con(
        0.0,
        Azul,
        "El tambor rebota los disparos. Tiene un eje en cada punta: 60 centímetros de acero.",
    ),
    ro_con(5.4, Decidida, "Los ejes, entonces."),
];

pub const TAMBOR_FRENADO: [Frase; 1] = [brujula_con(
    0.0,
    Verde,
    "¡Enredaderas en el tambor! Frenado 4 segundos: los ejes aguantan la mitad.",
)];
