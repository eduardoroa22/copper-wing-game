use super::guion::{Frase, brujula, brujula_con, mateo_con, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeMateo::{Apurado, Risa, Sereno};
use crate::juego::gestos::GestoDeRo::{Alerta, Decidida, Seria, Sonrisa};

pub const TITULO_DE_LOS_ESPEJOS: &str = "AGUAMANSA · LOS ESPEJOS";
pub const TITULO_DE_LAS_ESCLUSAS: &str = "AGUAMANSA · LAS ESCLUSAS";
pub const AVISO_DEL_DRENAJE: &str = "AVISO 8-A · CORPORACIÓN LA COSECHADORA\n\nDRENAJE PROGRAMADO DE AGUAMANSA.\nEL AGUA NO DECLARADA SERÁ RETIRADA.\n\nGRACIAS POR SU CAUDAL.";
pub const AVISO_DE_LAS_ESCLUSAS: &str =
    "AVISO 8-A · ANEXO 1\n\nUSO NO AUTORIZADO DE ESCLUSAS.\n\nGRACIAS POR SU CAUDAL.";

pub const LLEGADA_A_AGUAMANSA: [Frase; 6] = [
    mateo_con(
        2.0,
        Sereno,
        "¡Vecina! Bienvenida a Aguamansa. Perdona el barro: ayer todo esto era un espejo.",
    ),
    ro_con(7.8, Seria, "¿Y el agua?"),
    mateo_con(
        10.2,
        Apurado,
        "Se la están bebiendo. Ven detrás de la Garza, bajito. A ras del agua el cañón ni suda.",
    ),
    brujula(
        15.8,
        "Confirmado: a ras, el cañón se enfría 3,2 veces más rápido. En picado, el agua es un muro.",
    ),
    ro_con(21.4, Decidida, "A ras, entonces."),
    mateo_con(
        24.0,
        Sereno,
        "Yo me adelanto a abrirte las esclusas. ¡Cuida mis plantones!",
    ),
];

pub const ACHICADORA: [Frase; 2] = [
    brujula_con(
        0.0,
        Azul,
        "Achicadora bombeando. Nivel del campo: 11 metros menos. Sin agua cerca, el cañón hierve.",
    ),
    ro_con(5.6, Decidida, "Que la devuelva."),
];

pub const ACHICADORA_ROTA: [Frase; 1] = [brujula_con(
    0.0,
    Verde,
    "¡Válvula rota! Chorro de 46 metros. Los Segadores no flotan: lo acabo de comprobar.",
)];

pub const TRASPLANTADORA: [Frase; 2] = [
    brujula_con(
        0.0,
        Roja,
        "Trasplantadora al frente. Siembra minas en hilera, como si fueran arroz. Busca el hueco.",
    ),
    ro_con(5.6, Alerta, "O rompo la máquina."),
];

pub const BAGRE: [Frase; 3] = [
    mateo_con(0.4, Risa, "¡Ahí, vecina, debajo de ti! ¡El bagre!"),
    brujula_con(
        3.8,
        Azul,
        "No consta ningún bagre. Será un error del sensor.",
    ),
    mateo_con(8.0, Risa, "¡Seis metros, vecina! ¡Te lo dije!"),
];

pub const ESCLUSAS: [Frase; 4] = [
    mateo_con(
        1.0,
        Sereno,
        "Las esclusas de mi abuelo. Con agua alta, pasa por encima. Con agua baja, por debajo.",
    ),
    brujula(
        7.0,
        "Las ruedas de latón todavía giran: cuatro disparos y la compuerta se aparta del todo.",
    ),
    ro_con(12.8, Sonrisa, "Cuatro. Fácil."),
    brujula_con(
        47.0,
        Roja,
        "Ojo: algunas compuertas perdieron el freno. Suben y bajan cada 2,6 segundos.",
    ),
];

pub const FINAL_DE_LAS_ESCLUSAS: [Frase; 3] = [
    mateo_con(
        1.0,
        Apurado,
        "Ahí empieza la laguna. Mira la orilla, vecina: sigue bajando.",
    ),
    brujula_con(
        6.0,
        Azul,
        "Algo bombea desde el centro. Caudal estimado: un río entero, sin recibo.",
    ),
    ro_con(11.4, Decidida, "Pues a cobrarle."),
];
