use glam::Vec3;

use super::{Ramaje, Trazado, ramaje_de_zarza, trazar};

fn trazado(crecimiento: f32) -> Trazado {
    Trazado {
        tramos: 12,
        grosor: 1.0,
        punta: 0.3,
        hojas_cada: 2,
        largo_de_hoja: 2.0,
        crecimiento,
        tiempo: 0.0,
        brillo_de_la_punta: 0.0,
    }
}

#[test]
fn una_enredadera_crece_por_tramos_con_nudos_y_hojas() {
    let mut ramaje = Ramaje::default();
    trazar(|avance| Vec3::X * avance * 10.0, &trazado(1.0), &mut ramaje);
    assert_eq!(ramaje.tallos.len(), 12);
    assert_eq!(ramaje.nudos.len(), 3);
    assert_eq!(ramaje.hojas.len(), 6);
    let punta = ramaje.tallos[11].to_scale_rotation_translation().1;
    let base = ramaje.tallos[0].to_scale_rotation_translation();
    assert!(base.0.x > ramaje.tallos[11].to_scale_rotation_translation().0.x);
    assert!(base.1.abs_diff_eq(punta, 1e-4));
}

#[test]
fn sin_crecer_no_hay_enredadera() {
    let mut ramaje = Ramaje::default();
    trazar(|avance| Vec3::X * avance, &trazado(0.0), &mut ramaje);
    assert!(ramaje.tallos.is_empty() && ramaje.hojas.is_empty());
}

#[test]
fn la_zarza_son_cuatro_enredaderas_que_llegan_a_su_radio() {
    let centro = Vec3::new(0.0, 0.0, -60.0);
    let ramaje = ramaje_de_zarza(centro, 2.0, 1.0);
    assert_eq!(ramaje.tallos.len(), 4 * 22);
    let alcance = ramaje
        .tallos
        .iter()
        .map(|tallo| tallo.w_axis.truncate().distance(centro))
        .fold(0.0, f32::max);
    assert!((18.0..27.0).contains(&alcance), "{alcance}");
}

#[test]
fn al_florecer_estalla_en_esporas_doradas_y_luego_se_calma() {
    let centro = Vec3::ZERO;
    let al_florecer = ramaje_de_zarza(centro, 0.1, 0.3);
    let despues = ramaje_de_zarza(centro, 2.0, 1.0);
    assert!(al_florecer.brillos.len() > despues.brillos.len() + 30);
}
