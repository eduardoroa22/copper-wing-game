use glam::Vec2;

use super::cosechadora::{Cosechadora, Etapa};

const CUADRO: f32 = 1.0 / 60.0;

fn avanzar(cosechadora: &mut Cosechadora, segundos: f32) {
    for _ in 0..(segundos / CUADRO) as u32 {
        cosechadora.actualizar(CUADRO);
    }
}

#[test]
fn lejana_se_ve_en_el_horizonte_y_durante_el_asedio_se_esconde() {
    let mut cosechadora = Cosechadora::nueva();
    assert!(cosechadora.esta_a_la_vista());
    assert_eq!(cosechadora.lejania(), 1.0);
    cosechadora.asediar();
    assert!(!cosechadora.esta_a_la_vista());
    cosechadora.tragar();
    assert_eq!(cosechadora.etapa(), Etapa::Interior);
    assert!(!cosechadora.esta_a_la_vista());
}

#[test]
fn al_retirarse_se_aleja_inclinada_hasta_volver_al_horizonte() {
    let mut cosechadora = Cosechadora::nueva();
    cosechadora.tragar();
    cosechadora.retirarse();
    let cerca = cosechadora.transformacion(Vec2::ZERO);
    avanzar(&mut cosechadora, 4.0);
    let a_medias = cosechadora.transformacion(Vec2::ZERO);
    assert!(a_medias.w_axis.z < cerca.w_axis.z);
    assert!(a_medias.x_axis.y.abs() > 0.0);
    avanzar(&mut cosechadora, 4.5);
    assert_eq!(cosechadora.etapa(), Etapa::Lejana);
}
