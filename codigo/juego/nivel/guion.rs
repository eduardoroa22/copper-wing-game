use super::arrozales::AGUA;
use super::guion_de_la_arena::{CAMPO_DESPEJADO, LLEGADA, PERIMETRO, RUMBO_LIBRE};
use super::guion_de_la_incursion::{CAMARA, DIENTE_TRABADO, FUGA, INCURSION, SUCCION};
use super::guion_de_los_ataques::{CONTACTO_A_LAS_SEIS, EMPACADORA, TOLVA, TOLVA_DERRIBADA};
use super::guion_del_asedio::{HAZ, TAMBOR, TAMBOR_FRENADO};
use super::guion_del_rescate::{
    AUXILIO, DESGRANADORA, DESPEDIDA, MINAS, RETIRADA, SALVADO, TERRAZAS_LIMPIAS,
};
use super::guion_del_trillador::{NUCLEO_ABIERTO, PUAS, TRILLADOR};
use crate::juego::gestos::GestoDeBrujula::{self, Azul, Roja, Verde};
use crate::juego::gestos::GestoDeRo::{self, Alerta, Decidida, Sonrisa};
use crate::juego::gestos::{Gesto, GestoDeMateo};

pub struct Frase {
    pub momento: f32,
    pub gesto: Gesto,
    pub texto: &'static str,
}

pub(super) const fn brujula(momento: f32, texto: &'static str) -> Frase {
    brujula_con(momento, GestoDeBrujula::Ambar, texto)
}

pub(super) const fn brujula_con(momento: f32, gesto: GestoDeBrujula, texto: &'static str) -> Frase {
    Frase {
        momento,
        gesto: Gesto::Brujula(gesto),
        texto,
    }
}

pub(super) const fn ro(momento: f32, texto: &'static str) -> Frase {
    ro_con(momento, GestoDeRo::Seria, texto)
}

pub(super) const fn ro_con(momento: f32, gesto: GestoDeRo, texto: &'static str) -> Frase {
    Frase {
        momento,
        gesto: Gesto::Ro(gesto),
        texto,
    }
}

pub(super) const fn mateo_con(momento: f32, gesto: GestoDeMateo, texto: &'static str) -> Frase {
    Frase {
        momento,
        gesto: Gesto::Mateo(gesto),
        texto,
    }
}

pub const TUTORIAL: [Frase; 10] = [
    brujula(
        1.5,
        "Despegue correcto. Para moverte: W A S D o las flechas. Viento del este, 3 nudos.",
    ),
    ro(7.5, "Entendido."),
    brujula(
        9.5,
        "Toca Espacio: ráfaga de tres. Si el cañón se calienta, suéltalo: no es una regadera.",
    ),
    brujula(
        14.5,
        "Mantén Espacio para cargar: fija un blanco y estalla en grupo. Cuesta un 35 % de calor.",
    ),
    brujula(
        19.5,
        "Q y E: derrape lateral. Chispas incluidas, sin costo adicional.",
    ),
    brujula(
        24.5,
        "Dos toques de flecha: tirabuzón, looping o picado. Gastan derrape y me marean un 12 %.",
    ),
    brujula(
        29.5,
        "F lanza una bomba semilla. Enredaderas de crecimiento rápido: 4 metros por segundo.",
    ),
    brujula(
        34.5,
        "Mayúscula: turbo. Los bidones recargan el derrape. Las semillas doradas, el casco.",
    ),
    ro_con(39.0, Decidida, "Suficiente, Brújula."),
    brujula(
        41.0,
        "Última cosa: un chorro de riego enfría el cañón un 30 %. Tú decides.",
    ),
];

pub const GRAN_COSECHA: [Frase; 2] = [
    brujula_con(
        0.0,
        Verde,
        "¡Tres de un golpe! Rendimiento por hectárea: récord de la cooperativa.",
    ),
    ro_con(4.5, Sonrisa, "Así se cosecha."),
];

pub const ENJAMBRE: [Frase; 1] = [ro_con(0.0, Sonrisa, "Muchos. Bien.")];

pub const CULTIVOS: [Frase; 1] = [brujula(
    0.0,
    "Esos espantapájaros eran de la cooperativa. Ahora disparan. Vuela bajo y apágalos.",
)];

pub const FUMIGADORES: [Frase; 2] = [
    brujula(
        0.0,
        "Fumigador a la vista. Su nube no hace daño, pero no deja ver nada. Humedad: 100 %.",
    ),
    ro_con(6.0, Decidida, "Por encima, entonces."),
];

pub const SILOS: [Frase; 2] = [
    brujula(
        1.0,
        "Entrando en Los Silos. Humedad interior: 11 %. Ideal para el grano, pésimo para chocar.",
    ),
    brujula_con(
        37.0,
        Azul,
        "Mitad del túnel. Velocidad: 1,2 veces la recomendada por el fabricante.",
    ),
];

pub const COSECHADORA: [Frase; 3] = [
    brujula_con(
        1.0,
        Roja,
        "Fin del túnel. Firma térmica del tamaño de una montaña al frente.",
    ),
    ro_con(7.0, Alerta, "La veo."),
    brujula(
        10.0,
        "Puntos débiles marcados en dorado. Lo demás es blindaje de 40 centímetros.",
    ),
];

pub const FINAL: [Frase; 2] = [
    brujula_con(
        2.0,
        Verde,
        "La corporación registró la pérdida en su informe trimestral.",
    ),
    ro_con(6.5, Sonrisa, "Que registre esto."),
];

pub const TITULO_DE_CAMPOS: &str = "SECTOR 1 · CAMPOS EN ÓRBITA";
pub const TITULO_DE_SILOS: &str = "SECTOR 2 · LOS SILOS";
pub const TITULO_DE_COSECHADORA: &str = "SECTOR 3 · LA COSECHADORA";
pub const AVISO_FINAL: &str = "AVISO 7-C · CORPORACIÓN LA COSECHADORA\n\nVERDELUZ RECLASIFICADA COMO OBJETIVO PRIORITARIO.\n\nGRACIAS POR SU COSECHA.";
pub const COBRE_DERRIBADA: &str = "COBRE DERRIBADA";

pub fn todas_las_frases() -> impl Iterator<Item = &'static Frase> {
    let bloques: [&'static [Frase]; 35] = [
        &AGUA,
        &LLEGADA,
        &RUMBO_LIBRE,
        &PERIMETRO,
        &CAMPO_DESPEJADO,
        &TUTORIAL,
        &GRAN_COSECHA,
        &ENJAMBRE,
        &CULTIVOS,
        &FUMIGADORES,
        &TRILLADOR,
        &PUAS,
        &NUCLEO_ABIERTO,
        &AUXILIO,
        &SALVADO,
        &DESPEDIDA,
        &RETIRADA,
        &DESGRANADORA,
        &MINAS,
        &TERRAZAS_LIMPIAS,
        &HAZ,
        &TAMBOR,
        &TAMBOR_FRENADO,
        &SILOS,
        &COSECHADORA,
        &SUCCION,
        &INCURSION,
        &CAMARA,
        &FUGA,
        &DIENTE_TRABADO,
        &FINAL,
        &CONTACTO_A_LAS_SEIS,
        &TOLVA,
        &EMPACADORA,
        &TOLVA_DERRIBADA,
    ];
    bloques.into_iter().flatten()
}

#[cfg(test)]
mod pruebas {
    use super::{COSECHADORA, CULTIVOS, FINAL, FUMIGADORES, Frase, GRAN_COSECHA, SILOS, TUTORIAL};
    use crate::juego::nivel::arrozales::AGUA;
    use crate::juego::nivel::guion_de_la_arena::{CAMPO_DESPEJADO, LLEGADA, RUMBO_LIBRE};
    use crate::juego::nivel::guion_de_la_incursion::{CAMARA, FUGA, INCURSION, SUCCION};
    use crate::juego::nivel::guion_de_los_ataques::{
        CONTACTO_A_LAS_SEIS, EMPACADORA, TOLVA, TOLVA_DERRIBADA,
    };
    use crate::juego::nivel::guion_del_asedio::{HAZ, TAMBOR, TAMBOR_FRENADO};
    use crate::juego::nivel::guion_del_rescate::{
        AUXILIO, DESGRANADORA, DESPEDIDA, MINAS, RETIRADA, SALVADO, TERRAZAS_LIMPIAS,
    };
    use crate::juego::nivel::guion_del_trillador::{NUCLEO_ABIERTO, PUAS, TRILLADOR};
    use crate::juego::transmisiones::Hablante;

    fn bloques() -> [&'static [Frase]; 32] {
        [
            &AGUA,
            &LLEGADA,
            &RUMBO_LIBRE,
            &CAMPO_DESPEJADO,
            &GRAN_COSECHA,
            &CONTACTO_A_LAS_SEIS,
            &TOLVA,
            &EMPACADORA,
            &TOLVA_DERRIBADA,
            &TUTORIAL,
            &CULTIVOS,
            &FUMIGADORES,
            &TRILLADOR,
            &PUAS,
            &NUCLEO_ABIERTO,
            &AUXILIO,
            &SALVADO,
            &DESPEDIDA,
            &RETIRADA,
            &DESGRANADORA,
            &MINAS,
            &TERRAZAS_LIMPIAS,
            &HAZ,
            &TAMBOR,
            &TAMBOR_FRENADO,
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
            for frase in bloque
                .iter()
                .filter(|frase| frase.gesto.hablante() == Hablante::Ro)
            {
                assert!(frase.texto.split_whitespace().count() <= 6);
            }
        }
    }
}
