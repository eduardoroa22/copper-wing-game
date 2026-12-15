use super::{Acoso, Enjambre, Escuadra, PRIMERA_OLEADA};
use crate::juego::coreografia::{Cruce, EN_FILA, EN_V, Lado, Maniobra};
use crate::juego::proyectiles::Proyectiles;
use glam::{Vec2, Vec3};

fn avanzar(enjambre: &mut Enjambre, disparos: &mut Proyectiles, segundos: f32, hay_tregua: bool) {
    let cuadros = (segundos * 60.0) as u32;
    for _ in 0..cuadros {
        let acoso = Acoso {
            objetivo: Vec2::ZERO,
            velocidad_de_avance: 70.0,
            disparos: &mut *disparos,
            hay_tregua,
            trampa: None,
        };
        enjambre.actualizar(1.0 / 60.0, acoso);
    }
}

#[test]
fn la_primera_oleada_llega_completa_y_no_dispara_pero_la_segunda_si() {
    let mut enjambre = Enjambre::nuevo();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    avanzar(&mut enjambre, &mut disparos, PRIMERA_OLEADA + 0.1, false);
    assert!(enjambre.transformaciones().count() >= 4);
    avanzar(&mut enjambre, &mut disparos, 4.5, false);
    assert_eq!(disparos.transformaciones().count(), 0);
    avanzar(&mut enjambre, &mut disparos, 10.0, false);
    assert!(disparos.transformaciones().count() > 0);
}

#[test]
fn un_disparo_certero_derriba_un_segador() {
    let mut enjambre = Enjambre::nuevo();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    avanzar(&mut enjambre, &mut disparos, PRIMERA_OLEADA + 0.1, false);
    let lugar = enjambre.segadores[0].vuelo.posicion();
    let antes = enjambre.transformaciones().count();
    assert!(enjambre.derribar_en(lugar, 0.2).is_some());
    assert_eq!(enjambre.transformaciones().count(), antes - 1);
    assert!(enjambre.derribar_en(Vec3::Y * 900.0, 0.2).is_none());
}

#[test]
fn la_escuadra_de_atras_avisa_adelanta_sin_embestir_y_acaba_delante() {
    let mut enjambre = Enjambre::nuevo();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    let escuadra = Escuadra {
        maniobra: Maniobra::DesdeAtras {
            lado: Lado::Derecha,
            junto_a_la_pared: false,
        },
        formacion: EN_V,
        armada: false,
    };
    enjambre.lanzar_escuadra(escuadra, Vec2::ZERO);
    assert!(enjambre.aviso_trasero().is_some());
    assert_eq!(enjambre.transformaciones().count(), 0);
    for _ in 0..(12.0 * 60.0) as u32 {
        avanzar(&mut enjambre, &mut disparos, 1.0 / 60.0, true);
        assert!(enjambre.embestir(Vec3::ZERO, 1.0).is_none());
    }
    assert_eq!(enjambre.transformaciones().count(), 5);
    assert!(enjambre.blancos().all(|blanco| blanco.centro.z < -60.0));
    assert!(enjambre.aviso_trasero().is_none());
}

#[test]
fn el_cruce_pasa_de_lado_a_lado_y_se_va() {
    let mut enjambre = Enjambre::nuevo();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    let cruce = Cruce {
        desde: Vec2::new(-75.0, 18.0),
        hasta: Vec2::new(75.0, -14.0),
        comba: Vec2::ZERO,
        duracion: 3.0,
    };
    let escuadra = Escuadra {
        maniobra: Maniobra::Cruce(cruce),
        formacion: EN_FILA,
        armada: false,
    };
    enjambre.lanzar_escuadra(escuadra, Vec2::ZERO);
    avanzar(&mut enjambre, &mut disparos, 1.6, true);
    let lider = enjambre.blancos().map(|blanco| blanco.centro).next();
    assert!(lider.is_some_and(|lugar| lugar.z <= -25.0 && lugar.x.abs() < 40.0));
    avanzar(&mut enjambre, &mut disparos, 4.0, true);
    assert_eq!(enjambre.transformaciones().count(), 0);
}
