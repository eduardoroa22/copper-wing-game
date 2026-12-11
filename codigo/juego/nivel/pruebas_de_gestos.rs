use super::todas_las_frases;
use crate::juego::gestos::{Gesto, GestoDeBrujula, GestoDeRo};

fn gesto_de(texto: &str) -> Gesto {
    todas_las_frases()
        .find(|frase| frase.texto == texto)
        .map(|frase| frase.gesto)
        .unwrap_or_else(|| panic!("no existe la frase {texto}"))
}

#[test]
fn las_lineas_marcadas_de_ro_tienen_su_gesto() {
    let esperados = [
        ("Entendido.", GestoDeRo::Seria),
        ("Suficiente, Brújula.", GestoDeRo::Decidida),
        ("Muchos. Bien.", GestoDeRo::Sonrisa),
        ("Por encima, entonces.", GestoDeRo::Decidida),
        ("La veo.", GestoDeRo::Alerta),
        ("Que registre esto.", GestoDeRo::Sonrisa),
        ("Sujétate.", GestoDeRo::Decidida),
        ("Ráfagas cortas. Entendido.", GestoDeRo::Seria),
        ("A romperlos.", GestoDeRo::Decidida),
        ("¡A fondo!", GestoDeRo::Decidida),
        ("Diente trabado.", GestoDeRo::Sonrisa),
    ];
    for (texto, gesto) in esperados {
        assert_eq!(gesto_de(texto), Gesto::Ro(gesto), "{texto}");
    }
}

#[test]
fn brujula_duda_en_azul_y_se_alarma_en_rojo() {
    assert_eq!(
        gesto_de("…Eso quise decir."),
        Gesto::Brujula(GestoDeBrujula::Azul)
    );
    assert_eq!(
        gesto_de("¡Gira a la izquierda!"),
        Gesto::Brujula(GestoDeBrujula::Roja)
    );
}

#[test]
fn cada_uno_de_los_ocho_gestos_sale_al_menos_una_vez() {
    for gesto in Gesto::todos() {
        assert!(
            todas_las_frases().any(|frase| frase.gesto == gesto),
            "{gesto:?}"
        );
    }
}
