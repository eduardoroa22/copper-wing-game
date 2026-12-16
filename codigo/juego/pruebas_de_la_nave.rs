use super::{CASCO_COMPLETO, LIMITE_DEL_CAMPO, Nave};
use crate::juego::maniobra::Maniobra;
use glam::Vec2;

const CUADRO: f32 = 1.0 / 60.0;

fn volar(nave: &mut Nave, direccion: Vec2, cuadros: u32) {
    for _ in 0..cuadros {
        nave.actualizar(direccion, Vec2::ZERO, CUADRO);
    }
}

#[test]
fn el_borde_cede_pero_devuelve_la_nave() {
    let mut nave = Nave::default();
    volar(&mut nave, Vec2::X, 900);
    assert!(nave.posicion().x > LIMITE_DEL_CAMPO.x);
    assert!(nave.posicion().x < LIMITE_DEL_CAMPO.x + 6.0);
    assert!(nave.avisos_de_borde()[1] > 0.5);
    volar(&mut nave, Vec2::ZERO, 600);
    assert!(nave.posicion().x <= LIMITE_DEL_CAMPO.x + 0.1);
}

#[test]
fn sin_direccion_la_nave_se_queda_quieta() {
    let mut nave = Nave::default();
    nave.actualizar(Vec2::ZERO, Vec2::ZERO, 0.5);
    assert_eq!(nave.posicion(), Vec2::ZERO);
    assert_eq!(nave.avisos_de_borde(), [0.0; 4]);
}

#[test]
fn un_golpe_quita_casco_y_protege_un_momento() {
    let mut nave = Nave::default();
    assert!(nave.recibir_golpe(Vec2::X));
    assert!(!nave.recibir_golpe(Vec2::X));
    assert_eq!(nave.casco, CASCO_COMPLETO - 1);
}

#[test]
fn el_derrape_desplaza_de_golpe_y_protege_mientras_dura() {
    let mut nave = Nave::default();
    nave.derrapar(1.0);
    assert!(nave.esta_derrapando());
    assert!(!nave.recibir_golpe(Vec2::X));
    volar(&mut nave, Vec2::ZERO, 30);
    assert!(nave.posicion().x > 6.0);
    assert!(!nave.esta_derrapando());
    assert!(nave.recibir_golpe(Vec2::X));
}

#[test]
fn el_golpe_marca_la_nave_sin_ocultarla_y_se_apaga() {
    let mut nave = Nave::default();
    assert_eq!(nave.marca_del_golpe(), 0.0);
    assert!(nave.recibir_golpe(Vec2::X));
    assert!(nave.marca_del_golpe() > 0.9);
    volar(&mut nave, Vec2::ZERO, 120);
    assert_eq!(nave.marca_del_golpe(), 0.0);
}

#[test]
fn curar_devuelve_un_punto_sin_pasar_del_maximo() {
    let mut nave = Nave::default();
    nave.curar();
    assert_eq!(nave.casco, CASCO_COMPLETO);
    assert!(nave.recibir_golpe(Vec2::X));
    nave.curar();
    assert_eq!(nave.casco, CASCO_COMPLETO);
}

#[test]
fn sin_casco_la_nave_cae() {
    let mut nave = Nave::default();
    for _ in 0..CASCO_COMPLETO {
        assert!(nave.recibir_golpe(Vec2::Y));
        volar(&mut nave, Vec2::ZERO, 120);
    }
    assert!(nave.esta_derribada());
    volar(&mut nave, Vec2::ZERO, 300);
    assert!(nave.termino_de_caer());
}

#[test]
fn el_looping_sube_y_deja_la_nave_donde_estaba() {
    let mut nave = Nave::default();
    assert!(nave.maniobrar(Maniobra::Looping));
    assert!(!nave.maniobrar(Maniobra::Picado));
    let mut mas_alta = 0.0_f32;
    for _ in 0..90 {
        volar(&mut nave, Vec2::ZERO, 1);
        mas_alta = mas_alta.max(nave.posicion().y);
    }
    assert!(nave.maniobra().is_none());
    assert!(mas_alta > 7.5);
    assert!(nave.posicion().y.abs() < 0.6);
}

#[test]
fn el_tirabuzon_esquiva_de_lado_y_un_golpe_corta_el_looping() {
    let mut nave = Nave::default();
    assert!(nave.maniobrar(Maniobra::Tirabuzon { sentido: -1.0 }));
    assert!(nave.esta_derrapando());
    volar(&mut nave, Vec2::ZERO, 40);
    assert!(nave.posicion().x < -5.0);
    assert!(nave.maniobra().is_none());
    assert!(nave.maniobrar(Maniobra::Looping));
    volar(&mut nave, Vec2::ZERO, 20);
    assert!(nave.recibir_golpe(Vec2::Y));
    assert!(nave.maniobra().is_none());
}
