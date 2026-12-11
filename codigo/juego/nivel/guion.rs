use crate::juego::transmisiones::Hablante;

pub struct Frase {
    pub momento: f32,
    pub hablante: Hablante,
    pub texto: &'static str,
}

pub(super) const fn brujula(momento: f32, texto: &'static str) -> Frase {
    Frase {
        momento,
        hablante: Hablante::Brujula,
        texto,
    }
}

pub(super) const fn ro(momento: f32, texto: &'static str) -> Frase {
    Frase {
        momento,
        hablante: Hablante::Ro,
        texto,
    }
}

pub const TUTORIAL: [Frase; 8] = [
    brujula(
        1.5,
        "Despegue correcto. Para moverte: W A S D o las flechas. Viento del este, 3 nudos.",
    ),
    ro(7.5, "Entendido."),
    brujula(
        9.5,
        "Espacio dispara. Si el cañón se calienta, suéltalo: no es una regadera.",
    ),
    brujula(
        16.0,
        "Q y E: derrape lateral. Chispas incluidas, sin costo adicional.",
    ),
    brujula(
        22.5,
        "F lanza una bomba semilla. Enredaderas de crecimiento rápido: 4 metros por segundo.",
    ),
    brujula(
        29.0,
        "Mayúscula: turbo. Los bidones recargan el derrape. Las semillas doradas, el casco.",
    ),
    ro(35.5, "Suficiente, Brújula."),
    brujula(
        37.5,
        "Última cosa: un chorro de riego enfría el cañón un 30 %. Tú decides.",
    ),
];

pub const ENJAMBRE: [Frase; 1] = [ro(0.0, "Muchos. Bien.")];

pub const CULTIVOS: [Frase; 1] = [brujula(
    0.0,
    "Esos espantapájaros eran de la cooperativa. Ahora disparan. Vuela bajo y apágalos.",
)];

pub const FUMIGADORES: [Frase; 2] = [
    brujula(
        0.0,
        "Fumigador a la vista. Su nube no hace daño, pero no deja ver nada. Humedad: 100 %.",
    ),
    ro(6.0, "Por encima, entonces."),
];

pub const TRILLADOR: [Frase; 3] = [
    brujula(
        0.0,
        "Contacto pesado al frente: un Trillador. 38 toneladas de rodillo con púas.",
    ),
    brujula(14.0, "¡Gira a la izquierda!"),
    brujula(16.5, "…Eso quise decir."),
];

pub const SILOS: [Frase; 2] = [
    brujula(
        1.0,
        "Entrando en Los Silos. Humedad interior: 11 %. Ideal para el grano, pésimo para chocar.",
    ),
    brujula(
        37.0,
        "Mitad del túnel. Velocidad: 1,2 veces la recomendada por el fabricante.",
    ),
];

pub const COSECHADORA: [Frase; 3] = [
    brujula(
        1.0,
        "Fin del túnel. Firma térmica del tamaño de una montaña al frente.",
    ),
    ro(7.0, "La veo."),
    brujula(
        10.0,
        "Puntos débiles marcados en dorado. Lo demás es blindaje de 40 centímetros.",
    ),
];

pub const FINAL: [Frase; 2] = [
    brujula(
        2.0,
        "La corporación registró la pérdida en su informe trimestral.",
    ),
    ro(6.5, "Que registre esto."),
];

pub const TITULO_DE_CAMPOS: &str = "SECTOR 1 · CAMPOS EN ÓRBITA";
pub const TITULO_DE_SILOS: &str = "SECTOR 2 · LOS SILOS";
pub const TITULO_DE_COSECHADORA: &str = "SECTOR 3 · LA COSECHADORA";
pub const AVISO_FINAL: &str = "AVISO 7-C · CORPORACIÓN LA COSECHADORA\n\nVERDELUZ RECLASIFICADA COMO OBJETIVO PRIORITARIO.\n\nGRACIAS POR SU COSECHA.";
pub const NIVEL_COMPLETADO: &str = "NIVEL 1 COMPLETADO";
pub const AYUDA_PARA_REPETIR: &str = "ENTER: VOLVER A VOLAR";
pub const COBRE_DERRIBADA: &str = "COBRE DERRIBADA";

#[cfg(test)]
mod pruebas {
    use super::{COSECHADORA, CULTIVOS, FINAL, FUMIGADORES, Frase, SILOS, TRILLADOR, TUTORIAL};
    use crate::juego::nivel::guion_de_la_incursion::{CAMARA, FUGA, INCURSION, SUCCION};
    use crate::juego::transmisiones::Hablante;

    fn bloques() -> [&'static [Frase]; 11] {
        [
            &TUTORIAL,
            &CULTIVOS,
            &FUMIGADORES,
            &TRILLADOR,
            &SILOS,
            &COSECHADORA,
            &SUCCION,
            &INCURSION,
            &CAMARA,
            &FUGA,
            &FINAL,
        ]
    }

    #[test]
    fn cada_bloque_va_en_orden_y_deja_tiempo_para_leer() {
        for bloque in bloques() {
            for pareja in bloque.windows(2) {
                assert!(pareja[1].momento - pareja[0].momento >= 2.0);
            }
        }
    }

    #[test]
    fn ro_nunca_dice_mas_de_seis_palabras() {
        for bloque in bloques() {
            for frase in bloque.iter().filter(|frase| frase.hablante == Hablante::Ro) {
                assert!(frase.texto.split_whitespace().count() <= 6);
            }
        }
    }
}
