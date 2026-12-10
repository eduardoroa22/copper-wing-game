use super::{Nivel, Sector, Simulacion};
use crate::juego::sucesos::Suceso;
use crate::motor::Entrada;

#[test]
fn una_nave_quieta_termina_derribada_y_la_partida_vuelve_a_empezar() {
    let mut simulacion = Simulacion::nueva();
    let entrada = Entrada::default();
    let mut derribos = 0;
    for _ in 0..(180 * 60) {
        let sucesos = simulacion.avanzar(&entrada, 1.0 / 60.0);
        derribos += sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::NaveDerribada)
            .count();
        if derribos > 0 && !simulacion.nave.esta_derribada() {
            break;
        }
    }
    assert_eq!(derribos, 1);
    assert_eq!(simulacion.nave.casco_restante(), 1.0);
}

#[test]
fn al_caer_en_los_silos_se_reaparece_al_empezar_el_tunel() {
    let mut simulacion = Simulacion::empezar(Nivel::desde(Sector::Silos));
    simulacion.puntos_del_sector = 700;
    simulacion.puntaje.volver_a(900);
    let entrada = Entrada::default();
    let mut cayo = false;
    for _ in 0..(120 * 60) {
        let sucesos = simulacion.avanzar(&entrada, 1.0 / 60.0);
        cayo |= sucesos.contains(&Suceso::NaveDerribada);
        if cayo && !simulacion.nave.esta_derribada() {
            break;
        }
    }
    assert!(cayo);
    assert_eq!(simulacion.nivel.sector(), Sector::Silos);
    assert_eq!(simulacion.puntaje.actual(), 700);
}
