use super::Efectos;
use crate::juego::lluvia_de_semillas::DURACION_DE_LA_LLUVIA;
use crate::juego::sucesos::Suceso;
use glam::Vec3;

#[test]
fn vencer_a_la_cosechadora_hace_llover_semillas_un_rato() {
    let mut efectos = Efectos::nuevos();
    efectos.actualizar(70.0, 0.5);
    assert_eq!(efectos.semillas().count(), 0);
    efectos.estallar_por(Suceso::CosechadoraVencida, Vec3::ZERO);
    efectos.actualizar(70.0, 0.5);
    assert!(efectos.semillas().count() > 10);
    for _ in 0..((DURACION_DE_LA_LLUVIA + 4.0) * 30.0) as u32 {
        efectos.actualizar(70.0, 1.0 / 30.0);
    }
    assert_eq!(efectos.semillas().count(), 0);
}

#[test]
fn cada_estallido_enciende_un_destello_y_sus_chispas_brillan() {
    let mut efectos = Efectos::nuevos();
    assert_eq!(efectos.brillos().count(), 0);
    efectos.estallar_por(Suceso::SegadorDerribado, Vec3::NEG_Z * 60.0);
    assert!(efectos.brillos().count() > 1);
    efectos.actualizar(0.0, 3.0);
    assert_eq!(efectos.brillos().count(), 0);
}

#[test]
fn el_destello_del_golpe_se_apaga() {
    let mut efectos = Efectos::nuevos();
    efectos.golpear_a_la_nave(Vec3::ZERO);
    assert_eq!(efectos.destello(), 1.0);
    efectos.actualizar(70.0, 5.0);
    assert!(efectos.destello() < 0.01);
}
