use super::guion::{Frase, brujula_con, mateo_con, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeMateo::{Apurado, Herido, Risa, Sereno};
use crate::juego::gestos::GestoDeRo::{Decidida, Seria, Sonrisa};

pub const AUXILIO: [Frase; 3] = [
    mateo_con(
        0.0,
        Apurado,
        "¡Aquí Mateo, en la Garza! ¡Tres Segadores detrás y yo con un motor de arrozal!",
    ),
    ro_con(4.8, Decidida, "Te veo, Garza."),
    brujula_con(
        7.0,
        Azul,
        "Arriba va el casco de la Garza. Pierde un 2,4 % por segundo y por Segador. No espera.",
    ),
];

pub const SALVADO: [Frase; 2] = [
    mateo_con(
        0.2,
        Risa,
        "¡Ja! ¡Así se trilla, vecina! Te presto mi segundo cañón: veinte segundos de láser doble.",
    ),
    ro_con(5.4, Sonrisa, "Buen regalo."),
];

pub const DESPEDIDA: [Frase; 1] = [mateo_con(
    0.0,
    Sereno,
    "Vuelvo a mis arrozales. Otro día te cuento la del bagre de seis metros.",
)];

pub const RETIRADA: [Frase; 2] = [
    mateo_con(
        0.2,
        Herido,
        "Me dieron en la hélice, pero la Garza flota. Me retiro. ¡No los dejes pasar, vecina!",
    ),
    ro_con(5.4, Seria, "Descansa, Garza."),
];

pub const DESGRANADORA: [Frase; 1] = [brujula_con(
    0.0,
    Roja,
    "Desgranadora en la cola, a 46 metros. Media vuelta con la C, o un sacacorchos y se pasa de largo.",
)];

pub const MINAS: [Frase; 1] = [brujula_con(
    0.0,
    Azul,
    "Minas de espinas, en racimos de cuatro. Si estalla una, estallan todas. Que les toque a ellos.",
)];

pub const TERRAZAS_LIMPIAS: [Frase; 1] = [brujula_con(
    0.0,
    Verde,
    "Tres terrazas limpias seguidas. La cooperativa paga bono: 500 puntos y mi respeto.",
)];
