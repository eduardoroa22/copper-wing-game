use super::{DESCANSO_ENTRE_LINEAS, DURACION_MAXIMA, Hablante, LINEA_DE_SEMILLA, Transmisiones};
use crate::juego::gestos::{Gesto, GestoDeBrujula, GestoDeRo};
use crate::juego::sucesos::Suceso;

fn texto(transmisiones: &Transmisiones) -> Option<&'static str> {
    transmisiones.linea.map(|(_, texto)| texto)
}

#[test]
fn brujula_reacciona_una_vez_y_luego_descansa() {
    let mut transmisiones = Transmisiones::default();
    transmisiones.reaccionar(&[Suceso::Disparo]);
    assert!(texto(&transmisiones).is_none());
    transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
    assert_eq!(texto(&transmisiones), Some(LINEA_DE_SEMILLA));
    transmisiones.actualizar(DURACION_MAXIMA + 0.1);
    assert!(texto(&transmisiones).is_none());
    transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
    assert!(texto(&transmisiones).is_none());
    transmisiones.actualizar(DESCANSO_ENTRE_LINEAS + 0.1);
    transmisiones.reaccionar(&[Suceso::BidonRecogido]);
    assert!(texto(&transmisiones).is_some());
}

#[test]
fn una_linea_del_guion_se_impone_y_dura_segun_su_largo() {
    let mut transmisiones = Transmisiones::default();
    transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
    transmisiones.decir(Gesto::por_defecto(Hablante::Ro), "Cuatro.");
    assert_eq!(
        transmisiones.linea,
        Some((Gesto::Ro(GestoDeRo::Seria), "Cuatro."))
    );
    transmisiones.actualizar(2.1);
    assert!(texto(&transmisiones).is_none());
}

#[test]
fn las_reacciones_de_brujula_ponen_el_gesto_de_su_animo() {
    let casos = [
        (Suceso::SemillaRecogida, GestoDeBrujula::Verde),
        (Suceso::Sobrecalentamiento, GestoDeBrujula::Roja),
        (Suceso::BancoDeNiebla, GestoDeBrujula::Ambar),
    ];
    for (suceso, esperado) in casos {
        let mut transmisiones = Transmisiones::default();
        transmisiones.reaccionar(&[suceso]);
        let semblante = transmisiones.semblante().expect("brujula habla");
        assert_eq!(semblante.gesto, Gesto::Brujula(esperado));
    }
}

#[test]
fn el_fundido_solo_se_pide_entre_gestos_distintos_del_mismo_hablante() {
    let roja = Gesto::Brujula(GestoDeBrujula::Roja);
    let azul = Gesto::Brujula(GestoDeBrujula::Azul);
    let mut transmisiones = Transmisiones::default();
    transmisiones.decir(roja, "¡Gira a la izquierda!");
    transmisiones.actualizar(2.5);
    assert!(texto(&transmisiones).is_none());
    transmisiones.actualizar(0.04);
    transmisiones.decir(azul, "…Eso quise decir.");
    assert_eq!(
        transmisiones
            .semblante()
            .and_then(|semblante| semblante.anterior),
        Some(roja)
    );
    transmisiones.decir(Gesto::Ro(GestoDeRo::Decidida), "Brújula.");
    assert_eq!(
        transmisiones
            .semblante()
            .and_then(|semblante| semblante.anterior),
        None
    );
    transmisiones.actualizar(DURACION_MAXIMA + 0.1);
    transmisiones.actualizar(1.0);
    transmisiones.decir(Gesto::Ro(GestoDeRo::Sonrisa), "Muchos. Bien.");
    assert_eq!(
        transmisiones
            .semblante()
            .and_then(|semblante| semblante.anterior),
        None
    );
}
