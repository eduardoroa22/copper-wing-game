use super::amenazas::Amenazas;
use super::enjambre::Acoso;
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use glam::{Vec2, Vec3};

fn avanzar(amenazas: &mut Amenazas, segundos: f32) -> Vec<Suceso> {
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 5.0);
    let mut sucesos = Vec::new();
    for _ in 0..(segundos * 60.0) as u32 {
        let acoso = Acoso {
            objetivo: Vec2::ZERO,
            velocidad_de_avance: 70.0,
            disparos: &mut disparos,
            hay_tregua: false,
            trampa: None,
        };
        amenazas.actualizar(1.0 / 60.0, acoso, &mut sucesos);
    }
    sucesos
}

#[test]
fn sin_ordenes_no_aparece_ningun_jefe() {
    let mut amenazas = Amenazas::nuevas();
    let sucesos = avanzar(&mut amenazas, 120.0);
    assert!(!sucesos.contains(&Suceso::JefeAparece));
    assert!(!sucesos.contains(&Suceso::CosechadoraLlega));
    assert_eq!(amenazas.vida_del_jefe(), 0.0);
}

#[test]
fn el_trillador_convocado_embiste_y_cae_a_disparos() {
    let mut amenazas = Amenazas::nuevas();
    let mut sucesos = Vec::new();
    amenazas.convocar_trillador(Vec2::ZERO, &mut sucesos);
    amenazas.convocar_trillador(Vec2::ZERO, &mut sucesos);
    assert_eq!(sucesos, vec![Suceso::JefeAparece]);
    assert!(avanzar(&mut amenazas, 8.0).contains(&Suceso::JefeEmbiste));
    let mut ultimo = None;
    while let Some(lugar) = amenazas.trillador() {
        ultimo = amenazas.recibir_disparo(lugar, 0.5).map(|baja| baja.suceso);
    }
    assert_eq!(ultimo, Some(Suceso::JefeDerribado));
    assert_eq!(amenazas.jefes().count(), 0);
}

#[test]
fn la_cosechadora_convocada_llega_con_sus_puntos_debiles() {
    let mut amenazas = Amenazas::nuevas();
    let mut sucesos = Vec::new();
    amenazas.convocar_cosechadora(&mut sucesos);
    assert_eq!(sucesos, vec![Suceso::CosechadoraLlega]);
    avanzar(&mut amenazas, 6.0);
    assert_eq!(amenazas.vida_del_jefe(), 1.0);
    assert_eq!(amenazas.seniales_de_puntos_debiles().count(), 2);
    assert!(amenazas.recibir_disparo(Vec3::Y * 900.0, 0.5).is_none());
}

#[test]
fn el_trillador_convocado_es_un_blanco() {
    let mut amenazas = Amenazas::nuevas();
    amenazas.convocar_trillador(Vec2::ZERO, &mut Vec::new());
    avanzar(&mut amenazas, 0.5);
    let lugar = amenazas.trillador().unwrap_or(Vec3::Y * 900.0);
    assert!(
        amenazas
            .blancos()
            .iter()
            .any(|blanco| blanco.centro == lugar)
    );
}
