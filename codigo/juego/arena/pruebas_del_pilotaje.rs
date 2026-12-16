use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use super::{Gobierno, Orden, Pilotaje, RADIO_DEL_CERCO};

const CUADRO: f32 = 1.0 / 60.0;
const VELOCIDAD: f32 = 50.0;

fn volar(pilotaje: &mut Pilotaje, direccion: Vec2, segundos: f32) -> f32 {
    let mut mas_lejos = 0.0f32;
    for _ in 0..(segundos / CUADRO).round() as u32 {
        pilotaje.avanzar(&Orden {
            direccion,
            velocidad: VELOCIDAD,
            posicion: Vec2::ZERO,
            delta: CUADRO,
        });
        mas_lejos = mas_lejos.max(pilotaje.marco().lugar.with_y(0.0).length());
    }
    mas_lejos
}

fn libre() -> Pilotaje {
    let mut pilotaje = Pilotaje::desde(Vec3::ZERO);
    pilotaje.gobernar(Gobierno::Libre);
    volar(&mut pilotaje, Vec2::ZERO, 1.6);
    pilotaje
}

#[test]
fn sobre_el_riel_el_mando_no_cambia_el_rumbo() {
    let mut pilotaje = Pilotaje::desde(Vec3::Z * 400.0);
    volar(&mut pilotaje, Vec2::ONE, 2.0);
    assert!(pilotaje.marco().rumbo().abs_diff_eq(Vec3::NEG_Z, 1e-4));
    assert_eq!(pilotaje.factor_de_avance(), 1.0);
}

#[test]
fn al_entrar_el_avance_se_frena_en_un_segundo_y_medio() {
    let mut pilotaje = Pilotaje::desde(Vec3::ZERO);
    pilotaje.gobernar(Gobierno::Libre);
    volar(&mut pilotaje, Vec2::ZERO, 0.75);
    let a_medias = pilotaje.factor_de_avance();
    volar(&mut pilotaje, Vec2::ZERO, 0.8);
    assert!(a_medias < 0.9 && a_medias > 0.8);
    assert!((pilotaje.factor_de_avance() - 0.7).abs() < 1e-4);
}

#[test]
fn la_palanca_a_la_derecha_da_una_vuelta_completa_en_unos_cinco_segundos() {
    let mut pilotaje = libre();
    volar(&mut pilotaje, Vec2::X, 1.2);
    assert!(pilotaje.marco().rumbo().x > 0.8);
    volar(&mut pilotaje, Vec2::X, 3.6);
    assert!(pilotaje.marco().rumbo().dot(Vec3::NEG_Z) > 0.8);
}

#[test]
fn subir_levanta_el_morro_y_al_soltar_se_nivela() {
    let mut pilotaje = libre();
    volar(&mut pilotaje, Vec2::Y, 1.0);
    assert!(pilotaje.marco().rumbo().y > 0.4);
    volar(&mut pilotaje, Vec2::ZERO, 2.0);
    assert!(pilotaje.marco().rumbo().y.abs() < 0.02);
    assert!(pilotaje.marco().lugar.y > 10.0);
}

#[test]
fn el_perimetro_devuelve_a_la_nave_aunque_nadie_gire() {
    for direccion in [Vec2::ZERO, Vec2::new(0.4, 0.0), Vec2::new(-0.4, 0.0)] {
        let mut pilotaje = libre();
        let mas_lejos = volar(&mut pilotaje, direccion, 60.0);
        assert!(mas_lejos < RADIO_DEL_CERCO + 45.0, "{mas_lejos}");
    }
}

#[test]
fn la_vuelta_en_u_invierte_el_rumbo_y_no_se_encadena() {
    let mut pilotaje = libre();
    let antes = pilotaje.marco().rumbo();
    assert!(pilotaje.dar_la_vuelta(1.0));
    assert!(!pilotaje.dar_la_vuelta(1.0));
    volar(&mut pilotaje, Vec2::ZERO, 1.3);
    assert!(pilotaje.marco().rumbo().dot(antes) < -0.98);
    assert!(!pilotaje.esta_dando_la_vuelta());
}

#[test]
fn sobre_el_riel_no_hay_vuelta_en_u() {
    let mut pilotaje = Pilotaje::desde(Vec3::ZERO);
    assert!(!pilotaje.dar_la_vuelta(1.0));
}

#[test]
fn al_salir_se_alinea_sola_y_vuelve_al_centro_de_altura() {
    let mut pilotaje = libre();
    volar(&mut pilotaje, Vec2::new(1.0, 1.0), 2.0);
    pilotaje.gobernar(Gobierno::Alinear);
    volar(&mut pilotaje, Vec2::ZERO, 8.0);
    assert!(pilotaje.esta_alineado());
    pilotaje.gobernar(Gobierno::Recto);
    volar(&mut pilotaje, Vec2::ZERO, 4.0);
    assert!(pilotaje.marco().guiniada.abs() < 0.01 * PI);
    assert_eq!(pilotaje.libertad(), 0.0);
}
