use super::guion::{Frase, brujula_con, mateo_con, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeMateo::{Apurado, Risa};
use crate::juego::gestos::GestoDeRo::{Alerta, Decidida, Seria, Sonrisa};

pub const TITULO_DE_LA_LAGUNA: &str = "AGUAMANSA · LA DRENADORA";
pub const AVISO_DE_LA_LAGUNA: &str = "AVISO 8-A · ANEXO 2\n\nESTACIÓN DE BOMBEO FUERA DE SERVICIO.\nCAUDAL DEVUELTO SIN AUTORIZACIÓN.\n\nGRACIAS POR SU CAUDAL.";

pub const LAGUNA: [Frase; 3] = [
    mateo_con(
        0.8,
        Apurado,
        "Ahí empieza la laguna. Mira la orilla, vecina: sigue bajando.",
    ),
    brujula_con(
        5.6,
        Roja,
        "La Drenadora: estación de bombeo con patas. Se bebe un río por minuto y no deja propina.",
    ),
    ro_con(11.4, Alerta, "Cortemos las mangueras."),
];

pub const PATAS: [Frase; 3] = [
    brujula_con(
        0.5,
        Roja,
        "Se levanta. Cuatro patas, cuatro rodillas hidráulicas. Cuando pisa, la ola mide 11 metros: sube.",
    ),
    mateo_con(
        6.2,
        Apurado,
        "¡Se va a parar encima de ti! ¡Pásale por debajo, vecina, bien pegada al agua!",
    ),
    ro_con(11.6, Decidida, "Por debajo. Bien."),
];

pub const DEPOSITO: [Frase; 3] = [
    brujula_con(
        0.5,
        Azul,
        "Depósito lleno y blindaje entero. Probabilidad de reventarlo: 4 %. Sugiero retirada.",
    ),
    ro_con(6.2, Seria, "Que se ahogue."),
    brujula_con(
        8.8,
        Verde,
        "…La válvula del centro. Cuando se abra, una bomba semilla con la F. No podrá vaciarse.",
    ),
];

pub const VALVULA_TRABADA: [Frase; 1] = [brujula_con(
    0.0,
    Verde,
    "¡Válvula trabada! La presión sube y los ojos de buey no están hechos para esto. ¡Dispárales!",
)];

pub const OLA: [Frase; 1] = [brujula_con(
    0.2,
    Roja,
    "¡Revienta! Toda el agua de Aguamansa viene hacia aquí. Sube. Sube. ¡SUBE!",
)];

pub const FINAL_DE_AGUAMANSA: [Frase; 3] = [
    mateo_con(
        0.8,
        Risa,
        "¡El agua, vecina! ¡Mira cómo vuelve! ¡Esta noche hay arroz para toda la cooperativa!",
    ),
    brujula_con(
        6.4,
        Verde,
        "Nivel de la laguna: restaurado. Y sigue sin constar ningún bagre.",
    ),
    ro_con(11.6, Sonrisa, "Yo lo vi, Brújula."),
];
