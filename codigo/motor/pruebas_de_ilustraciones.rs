use glam::{Vec2, Vec3};

use super::{
    Astro, IdIlustracion, Ilustracion, desplazamiento_por_paralaje, destino_del_astro,
    ventana_de_uv,
};
use crate::motor::Camara;

const ASPECTO_ANCHO: f32 = 16.0 / 9.0;

fn cerca(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
}

fn camara_quieta() -> Camara {
    Camara {
        posicion: Vec3::ZERO,
        objetivo: Vec3::NEG_Z,
        ..Camara::default()
    }
}

#[test]
fn una_imagen_ancha_en_pantalla_ancha_se_ve_entera() {
    let lamina = Ilustracion::a_pantalla_completa(IdIlustracion(0));
    let ventana = ventana_de_uv(&lamina, ASPECTO_ANCHO, ASPECTO_ANCHO);
    assert!(cerca(ventana, [0.0, 0.0, 1.0, 1.0]));
}

#[test]
fn en_pantalla_cuadrada_se_recortan_los_lados_sin_deformar() {
    let lamina = Ilustracion::a_pantalla_completa(IdIlustracion(0));
    let ventana = ventana_de_uv(&lamina, ASPECTO_ANCHO, 1.0);
    let ancho = ventana[2] - ventana[0];
    assert!((ancho - 9.0 / 16.0).abs() < 1e-4);
    assert!((ventana[0] + ventana[2] - 1.0).abs() < 1e-4);
    assert!(cerca(
        [ventana[1], ventana[3], 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0]
    ));
}

#[test]
fn el_acercamiento_va_del_cien_al_ciento_ocho_y_no_se_sale() {
    let base = Ilustracion::a_pantalla_completa(IdIlustracion(0));
    let deriva = Vec2::new(0.5, -0.5);
    let inicio = base.con_acercamiento(0.0, 1.08, deriva);
    let fin = base.con_acercamiento(1.0, 1.08, deriva);
    assert!((inicio.zoom - 1.0).abs() < 1e-5);
    assert!((fin.zoom - 1.08).abs() < 1e-5);
    let ventana = ventana_de_uv(&fin, ASPECTO_ANCHO, ASPECTO_ANCHO);
    assert!(((ventana[2] - ventana[0]) - 1.0 / 1.08).abs() < 1e-4);
    assert!(ventana.iter().all(|valor| (0.0..=1.0).contains(valor)));
    let mut anterior = 1.0;
    for paso in 0..=20 {
        let zoom = base.con_acercamiento(paso as f32 / 20.0, 1.08, deriva).zoom;
        assert!(zoom >= anterior);
        anterior = zoom;
    }
}

#[test]
fn el_astro_no_se_mueve_si_la_camara_mira_al_frente_desde_el_origen() {
    let desplazamiento = desplazamiento_por_paralaje(&camara_quieta(), ASPECTO_ANCHO, 0.04);
    assert!(desplazamiento.length() < 1e-5);
}

#[test]
fn el_astro_se_mueve_poco_y_al_reves_que_la_camara() {
    let camara = Camara {
        posicion: Vec3::new(6.0, 2.0, 0.0),
        objetivo: Vec3::new(6.0, 2.0, -30.0),
        ..Camara::default()
    };
    let desplazamiento = desplazamiento_por_paralaje(&camara, ASPECTO_ANCHO, 0.04);
    assert!(desplazamiento.x < 0.0 && desplazamiento.y < 0.0);
    assert!(desplazamiento.abs().max_element() <= 0.08);
    let lejos = Camara {
        posicion: Vec3::new(900.0, 0.0, 0.0),
        objetivo: Vec3::new(0.0, 0.0, -30.0),
        ..Camara::default()
    };
    let tope = desplazamiento_por_paralaje(&lejos, ASPECTO_ANCHO, 0.04);
    assert!(tope.abs().max_element() <= 0.08 + 1e-6);
}

#[test]
fn el_disco_del_astro_es_redondo_en_pixeles() {
    let astro = Astro {
        id: IdIlustracion(0),
        centro: Vec2::new(-0.6, 0.6),
        radio: 0.3,
        paralaje: 0.0,
        visibilidad: 1.0,
    };
    let [izquierda, abajo, derecha, arriba] =
        destino_del_astro(&astro, &camara_quieta(), ASPECTO_ANCHO);
    let ancho_en_pixeles = (derecha - izquierda) * 1280.0;
    let alto_en_pixeles = (arriba - abajo) * 720.0;
    assert!((ancho_en_pixeles - alto_en_pixeles).abs() < 1e-2);
}
