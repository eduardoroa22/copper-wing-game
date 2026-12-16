use super::guion::{Frase, brujula, brujula_con, ro, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeRo::Decidida;

pub const TITULO_DE_LA_ARENA: &str = "CAMPO ABIERTO";

pub const LLEGADA: [Frase; 1] = [brujula_con(
    1.0,
    Azul,
    "Se acaba el corredor: 680 metros de campo abierto. Ahí puedes girar hacia donde quieras.",
)];

pub const RUMBO_LIBRE: [Frase; 2] = [
    brujula(
        0.4,
        "Rumbo libre. Media vuelta con la C. Yo cuento Segadores en el radar, arriba a la izquierda.",
    ),
    ro_con(6.2, Decidida, "Cuenta en voz baja."),
];

pub const PERIMETRO: [Frase; 1] = [brujula_con(
    0.0,
    Roja,
    "Límite del campo a 340 metros. Corrijo el rumbo hacia el centro: allá afuera no hay riego.",
)];

pub const CAMPO_DESPEJADO: [Frase; 2] = [
    brujula_con(
        0.3,
        Verde,
        "Cero máquinas en el radar. Alineo la nave con el corredor, sin costo adicional.",
    ),
    ro(5.0, "Sigamos."),
];
