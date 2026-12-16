use glam::Mat4;

use super::{DIAMETRO_DE_LA_HELICE, Garza, GestoDelPiloto};

const CUADRO: f32 = 1.0 / 60.0;

fn volar(garza: &mut Garza, gesto: GestoDelPiloto, empuje: f32, segundos: f32) {
    for _ in 0..(segundos / CUADRO) as u32 {
        garza.actualizar(gesto, empuje, CUADRO);
    }
}

#[test]
fn la_helice_gira_mas_rapido_al_acelerar() {
    let avance = |empuje| {
        let mut garza = Garza::default();
        volar(&mut garza, GestoDelPiloto::Conducir, empuje, 4.0);
        let antes = garza.giro;
        garza.actualizar(GestoDelPiloto::Conducir, empuje, CUADRO);
        (garza.giro - antes).rem_euclid(std::f32::consts::TAU)
    };
    assert!(avance(0.0) > 0.05);
    assert!(avance(1.0) > avance(0.0) * 2.0);
    assert!(avance(1.0) < std::f32::consts::FRAC_PI_4);
}

#[test]
fn la_helice_cabe_en_la_jaula_y_no_se_mueve_del_eje() {
    let mut garza = Garza::default();
    let eje = garza.helice(Mat4::IDENTITY).w_axis;
    volar(&mut garza, GestoDelPiloto::Conducir, 1.0, 1.3);
    assert!(garza.helice(Mat4::IDENTITY).w_axis.abs_diff_eq(eje, 1e-5));
    const { assert!(DIAMETRO_DE_LA_HELICE < 0.5) };
}

#[test]
fn el_cambio_de_gesto_se_mezcla_y_termina() {
    let mut garza = Garza::default();
    volar(&mut garza, GestoDelPiloto::Conducir, 0.5, 1.0);
    volar(&mut garza, GestoDelPiloto::Despedirse, 0.5, 0.2);
    let mezclando = garza.gestos.actuacion();
    assert_eq!(mezclando.base.nombre, "conducir");
    assert!(
        mezclando
            .siguiente
            .is_some_and(|(_, avance)| avance > 0.2 && avance < 0.8)
    );
    volar(&mut garza, GestoDelPiloto::Despedirse, 0.5, 0.4);
    let despedida = garza.gestos.actuacion();
    assert_eq!(despedida.base.nombre, "despedirse");
    assert!(despedida.siguiente.is_none());
}
