use super::guion::{Frase, brujula, ro};

pub const SUCCION: [Frase; 2] = [
    brujula(
        1.0,
        "Temperatura interna: 420 grados. Probabilidad de supervivencia: 3\u{a0}%. No entres.",
    ),
    ro(6.2, "Sujétate."),
];

pub const INCURSION: [Frase; 3] = [
    brujula(
        1.5,
        "420 grados. El cañón tarda casi el doble en enfriar. Ráfagas cortas.",
    ),
    ro(6.5, "Ráfagas cortas. Entendido."),
    brujula(
        9.5,
        "Engranaje tractor al frente. Una bomba semilla podría trabarlo.",
    ),
];

pub const CAMARA: [Frase; 2] = [
    brujula(
        0.5,
        "Cámara de carga. Tres reguladores sujetan la cosecha. ¡Y vienen Segadores!",
    ),
    ro(5.5, "A romperlos."),
];

pub const FUGA: [Frase; 3] = [
    brujula(
        3.8,
        "¡Compuerta abierta! Todo el turbo, la cosecha sale con nosotros.",
    ),
    ro(8.9, "¡A fondo!"),
    brujula(
        11.5,
        "Luz de salida a 525 metros. Cielo despejado, humedad: 64\u{a0}%.",
    ),
];

pub const DIENTE_TRABADO: [Frase; 1] = [ro(0.4, "Diente trabado.")];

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
        assert_eq!(frase.hablante, Hablante::Ro);
        assert!(frase.texto.split_whitespace().count() <= 6);
    }

    #[test]
    fn cada_acto_del_interior_tiene_voz_de_los_dos() {
        for bloque in [&SUCCION[..], &INCURSION[..], &CAMARA[..], &FUGA[..]] {
            assert!(bloque.iter().any(|frase| frase.hablante == Hablante::Ro));
            assert!(
                bloque
                    .iter()
                    .any(|frase| frase.hablante == Hablante::Brujula)
            );
        }
    }
}
