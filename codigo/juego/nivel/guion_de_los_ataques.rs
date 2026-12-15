use super::guion::{Frase, brujula_con, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeRo::{Alerta, Decidida, Sonrisa};

pub const CONTACTO_A_LAS_SEIS: [Frase; 2] = [
    brujula_con(
        0.0,
        Roja,
        "¡Contacto a las seis! Segadores por detrás, a 35 metros. Mi retrovisor tiene 14 años.",
    ),
    ro_con(4.5, Alerta, "Que pasen. Luego, de frente."),
];

pub const TOLVA: [Frase; 2] = [
    brujula_con(
        0.5,
        Roja,
        "Tolva de carga: 9.000 toneladas de grano robado. Cuatro escotillas en la panza, sin blindaje.",
    ),
    ro_con(5.5, Decidida, "Abramos esa panza."),
];

pub const EMPACADORA: [Frase; 2] = [
    brujula_con(
        1.0,
        Azul,
        "Empacadora. Escudo frontal de 30 centímetros; la boca de carga se abre antes de cada paca de 450 kilos.",
    ),
    ro_con(6.0, Decidida, "Apunto a la boca."),
];

pub const TOLVA_DERRIBADA: [Frase; 2] = [
    brujula_con(
        0.5,
        Verde,
        "¡Tolva abajo! 9.000 toneladas de grano vuelven a Verdeluz. Bueno, caen sobre Verdeluz.",
    ),
    ro_con(5.0, Sonrisa, "Una menos."),
];
