use super::guion::{Frase, brujula, brujula_con, ro, ro_con};
use crate::juego::gestos::GestoDeBrujula::{Azul, Roja, Verde};
use crate::juego::gestos::GestoDeRo::{Decidida, Sonrisa};

pub const SUCCION: [Frase; 2] = [
    brujula_con(
        1.0,
        Azul,
        "Temperatura interna: 420 grados. Probabilidad de supervivencia: 3\u{a0}%. No entres.",
    ),
    ro_con(6.2, Decidida, "Sujétate."),
];

pub const INCURSION: [Frase; 3] = [
    brujula_con(
        1.5,
        Azul,
        "420 grados. El cañón tarda casi el doble en enfriar. Ráfagas cortas.",
    ),
    ro(6.5, "Ráfagas cortas. Entendido."),
    brujula(
        9.5,
        "Engranaje tractor al frente. Una bomba semilla podría trabarlo.",
    ),
];

pub const CAMARA: [Frase; 2] = [
    brujula_con(
        0.5,
        Roja,
        "Cámara de carga. Tres reguladores sujetan la cosecha. ¡Y vienen Segadores!",
    ),
    ro_con(5.5, Decidida, "A romperlos."),
];

pub const FUGA: [Frase; 3] = [
    brujula_con(
        3.8,
        Verde,
        "¡Compuerta abierta! Todo el turbo, la cosecha sale con nosotros.",
    ),
    ro_con(8.9, Decidida, "¡A fondo!"),
    brujula_con(
        11.5,
        Verde,
        "Luz de salida a 525 metros. Cielo despejado, humedad: 64\u{a0}%.",
    ),
];

pub const DIENTE_TRABADO: [Frase; 1] = [ro_con(0.4, Sonrisa, "Diente trabado.")];

pub const TITULO_DE_INCURSION: &str = "INTERIOR · LA COSECHADORA";

#[cfg(test)]
mod pruebas {
    use super::{CAMARA, DIENTE_TRABADO, FUGA, INCURSION, SUCCION};
    use crate::juego::transmisiones::Hablante;

    #[test]
    fn el_tres_por_ciento_no_se_separa_de_su_numero() {
        let linea = SUCCION[0].texto;
        assert!(linea.contains("3\u{a0}%"));
        assert!(!linea.contains("3 %"));
    }

    #[test]
    fn ro_celebra_el_diente_trabado_en_pocas_palabras() {
        let [frase] = DIENTE_TRABADO;
        assert_eq!(frase.gesto.hablante(), Hablante::Ro);
        assert!(frase.texto.split_whitespace().count() <= 6);
    }

    #[test]
    fn cada_acto_del_interior_tiene_voz_de_los_dos() {
        for bloque in [&SUCCION[..], &INCURSION[..], &CAMARA[..], &FUGA[..]] {
            assert!(
                bloque
                    .iter()
                    .any(|frase| frase.gesto.hablante() == Hablante::Ro)
            );
            assert!(
                bloque
                    .iter()
                    .any(|frase| frase.gesto.hablante() == Hablante::Brujula)
            );
        }
    }
}
