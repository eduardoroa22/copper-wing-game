use glam::{Mat4, Vec3};

use super::{Propulsor, Tobera, Vuelo, muestras_para};
use crate::juego::hangar::Aeronave;
use crate::motor::Escena;

const CUADRO: f32 = 1.0 / 60.0;

fn vuelo(turbo: f32, acrobacia: bool) -> Vuelo {
    Vuelo {
        nave: Mat4::from_rotation_y(std::f32::consts::PI) * Mat4::from_scale(Vec3::splat(2.8)),
        planta: &Aeronave::Cobre.ficha().planta,
        intensidad: 0.5,
        turbo,
        giro: 0.0,
        acrobacia,
    }
}

fn componer(propulsor: &Propulsor) -> Escena {
    let mut escena = Escena::default();
    propulsor.componer(&mut escena);
    escena
}

#[test]
fn la_tobera_apunta_hacia_atras_y_mide_lo_que_la_nave() {
    let tobera = Tobera::de_la_nave(vuelo(0.0, false).nave);
    assert!(tobera.atras.abs_diff_eq(Vec3::Z, 1e-5));
    assert!((tobera.tamanio - 2.8).abs() < 1e-4);
    assert!(tobera.lugar.z > 1.0);
}

#[test]
fn en_crucero_hay_pluma_pero_no_estelas_en_las_alas() {
    let mut propulsor = Propulsor::default();
    for _ in 0..30 {
        propulsor.actualizar(Some(&vuelo(0.0, false)), 70.0, CUADRO);
    }
    let escena = componer(&propulsor);
    assert_eq!(escena.plumas().len(), 2);
    assert!(escena.cintas().is_empty());
}

#[test]
fn el_derrape_deja_dos_estelas_que_se_apagan_al_caer() {
    let mut propulsor = Propulsor::default();
    for _ in 0..20 {
        propulsor.actualizar(Some(&vuelo(0.0, true)), 70.0, CUADRO);
    }
    assert_eq!(componer(&propulsor).cintas().len(), 2);
    for _ in 0..60 {
        propulsor.actualizar(None, 70.0, CUADRO);
    }
    let escena = componer(&propulsor);
    assert!(escena.cintas().is_empty());
    assert!(escena.plumas().is_empty());
}

#[test]
fn el_turbo_estira_la_pluma_y_suelta_anillos() {
    let mut propulsor = Propulsor::default();
    propulsor.actualizar(Some(&vuelo(0.0, false)), 70.0, CUADRO);
    let crucero = componer(&propulsor).plumas()[0].eje.length();
    for _ in 0..12 {
        propulsor.actualizar(Some(&vuelo(1.0, false)), 150.0, CUADRO);
    }
    let escena = componer(&propulsor);
    assert!(escena.plumas()[0].eje.length() > crucero * 1.7);
    assert!(escena.cintas().len() >= 3);
}

#[test]
fn en_calidad_baja_la_pluma_usa_menos_muestras_pero_no_desaparece() {
    assert!(muestras_para(0.4) < muestras_para(1.0));
    assert!(muestras_para(0.4) >= 4);
}
