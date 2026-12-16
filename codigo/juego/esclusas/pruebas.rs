use glam::{Vec2, Vec3};

use super::compuerta::{Compuerta, GOLPES_PARA_ABRIR, Paso};
use super::{Esclusas, NIVEL_ALTO, NIVEL_BAJO};
use crate::juego::nave::{LIMITE_DEL_CAMPO, RADIO_DE_CHOQUE};
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const AVANCE: f32 = 70.0;

#[test]
fn cada_compuerta_deja_un_paso_dentro_del_campo_aunque_se_balancee() {
    for paso in [Paso::PorArriba, Paso::PorAbajo] {
        let mut compuerta = Compuerta::nueva(-300.0, paso, true, 0.0);
        for _ in 0..300 {
            compuerta.actualizar(0.0, CUADRO);
            let al_otro_lado = LIMITE_DEL_CAMPO.y * paso.sentido();
            assert!(!compuerta.tapa(al_otro_lado, RADIO_DE_CHOQUE + 4.0));
            assert!(compuerta.tapa(-al_otro_lado, RADIO_DE_CHOQUE));
        }
    }
}

#[test]
fn el_agua_nunca_inunda_el_paso_por_el_que_hay_que_volar() {
    let arriba = Compuerta::nueva(0.0, Paso::PorArriba, false, 0.0);
    let abajo = Compuerta::nueva(0.0, Paso::PorAbajo, false, 0.0);
    assert!(arriba.borde() > NIVEL_ALTO + 8.0);
    assert!(abajo.borde() - NIVEL_BAJO > 20.0);
}

#[test]
fn cuatro_golpes_en_la_rueda_apartan_la_plancha_del_todo() {
    let mut esclusas = Esclusas::ya_dentro();
    esclusas.actualizar(AVANCE, CUADRO);
    let rueda = esclusas.blancos(AVANCE).next().map(|blanco| blanco.centro);
    let rueda = rueda.unwrap_or_default();
    let sucesos: Vec<_> = (0..GOLPES_PARA_ABRIR)
        .filter_map(|_| esclusas.recibir_disparo(rueda, 0.5))
        .map(|baja| baja.suceso)
        .collect();
    assert_eq!(sucesos.last(), Some(&Suceso::EsclusaAbierta));
    assert!(esclusas.recibir_disparo(rueda, 0.5).is_none());
    for _ in 0..120 {
        esclusas.actualizar(0.0, CUADRO);
    }
    let puerta = &esclusas.compuertas[0];
    for altura in [-LIMITE_DEL_CAMPO.y, 0.0, LIMITE_DEL_CAMPO.y] {
        assert!(!puerta.tapa(altura, RADIO_DE_CHOQUE));
    }
}

#[test]
fn una_compuerta_golpea_una_vez_y_empuja_hacia_el_paso() {
    let mut puerta = Compuerta::nueva(0.0, Paso::PorArriba, false, 0.0);
    assert!(puerta.chocar_con(Vec2::new(0.0, 12.0), 1.0).is_none());
    assert_eq!(puerta.chocar_con(Vec2::ZERO, 1.0), Some(Vec3::Y));
    assert_eq!(puerta.chocar_con(Vec2::ZERO, 1.0), None);
    assert!(puerta.detiene(Vec3::new(5.0, -4.0, 1.0)));
    assert!(!puerta.detiene(Vec3::new(5.0, 9.0, 1.0)));
}

#[test]
fn el_canion_de_esclusas_se_acaba() {
    let mut esclusas = Esclusas::a_lo_lejos();
    let mut segundos = 0.0;
    while !esclusas.termino() && segundos < 200.0 {
        esclusas.actualizar(AVANCE, CUADRO);
        segundos += CUADRO;
    }
    assert!((90.0..125.0).contains(&segundos), "{segundos}");
}
