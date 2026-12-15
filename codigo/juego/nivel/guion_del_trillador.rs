use super::guion::{Frase, brujula_con, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeRo::Decidida;

pub const TRILLADOR: [Frase; 4] = [
    brujula_con(
        0.0,
        Roja,
        "Contacto pesado al frente: un Trillador. 38 toneladas de rodillo con púas.",
    ),
    ro_con(5.4, Decidida, "Lo veo."),
    brujula_con(14.0, Roja, "¡Gira a la izquierda!"),
    brujula_con(16.5, Azul, "…Eso quise decir."),
];

pub const PUAS: [Frase; 1] = [brujula_con(
    0.0,
    Roja,
    "Lluvia de púas en abanico. Un doble derrape las desvía: lo medí con granizo.",
)];

pub const NUCLEO_ABIERTO: [Frase; 2] = [
    brujula_con(
        0.0,
        Verde,
        "¡Se recalentó! Abre el núcleo de la espalda para ventilar: 900 grados. Rodéalo.",
    ),
    ro_con(5.2, Decidida, "A la espalda."),
];
