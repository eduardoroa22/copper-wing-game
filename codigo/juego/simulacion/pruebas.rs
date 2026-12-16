use super::{Nivel, Sector, Simulacion};
use crate::juego::maniobra::Maniobra;
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Tecla};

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

#[test]
fn dos_toques_de_flecha_arriba_hacen_un_looping_y_la_sensibilidad_sobrevive_al_reinicio() {
    let mut simulacion = Simulacion::nueva();
    simulacion.fijar_sensibilidad(0.6);
    let mut entrada = Entrada::default();
    let cuadro = 1.0 / 60.0;
    for numero in 0..24 {
        if numero % 6 == 0 {
            entrada.pulsar(Tecla::ArrowUp);
        }
        if numero % 6 == 3 {
            entrada.soltar(Tecla::ArrowUp);
        }
        simulacion.avanzar(&entrada, cuadro);
        entrada.cerrar_cuadro();
    }
    assert_eq!(simulacion.nave.maniobra(), Some(Maniobra::Looping));
    simulacion.volver_a_empezar();
    assert_eq!(simulacion.sensibilidad, 0.6);
    assert_eq!(simulacion.nave.morro(), {
        let mut nave = crate::juego::nave::Nave::default();
        nave.fijar_sensibilidad(0.6);
        nave.morro()
    });
}

#[test]
fn mantener_el_disparo_carga_y_al_soltar_sale_un_tiro_que_estalla() {
    let mut simulacion = Simulacion::empezar(Nivel::desde(Sector::Silos));
    let mut espacio = Entrada::default();
    espacio.pulsar(Tecla::Space);
    let mut sucesos = Vec::new();
    for _ in 0..50 {
        sucesos.extend(simulacion.avanzar(&espacio, 1.0 / 60.0));
    }
    assert!(sucesos.contains(&Suceso::CargaIniciada));
    assert_eq!(
        sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::Disparo)
            .count(),
        3
    );
    assert_eq!(simulacion.arsenal.carga().progreso(), Some(1.0));
    for _ in 0..180 {
        sucesos.extend(simulacion.avanzar(&Entrada::default(), 1.0 / 60.0));
    }
    assert!(sucesos.contains(&Suceso::TiroCargado));
    assert!(sucesos.contains(&Suceso::EstallidoCargado));
    assert_eq!(simulacion.estadisticas.disparos, 4);
}
