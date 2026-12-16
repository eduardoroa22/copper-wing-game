use glam::Vec2;

use super::Rescate;
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;

fn volar(rescate: &mut Rescate, segundos: f32) -> Vec<Suceso> {
    let mut sucesos = Vec::new();
    for _ in 0..(segundos / CUADRO) as u32 {
        rescate.actualizar(CUADRO, Vec2::ZERO, &mut sucesos);
    }
    sucesos
}

#[test]
fn si_nadie_ayuda_mateo_se_retira_danado_antes_de_veinticinco_segundos() {
    let mut rescate = Rescate::default();
    assert!(rescate.nave().is_none());
    rescate.empezar();
    let sucesos = volar(&mut rescate, 25.0);
    assert_eq!(sucesos, [Suceso::MateoSeRetira]);
    volar(&mut rescate, 5.0);
    assert!(rescate.nave().is_none());
}

#[test]
fn al_caer_los_tres_perseguidores_mateo_acompania_y_se_despide() {
    let mut rescate = Rescate::default();
    rescate.empezar();
    assert!(volar(&mut rescate, 6.0).is_empty());
    assert!(rescate.casco() < 1.0 && rescate.casco() > 0.7);
    let mut derribados = 0;
    for _ in 0..12 {
        let blanco = rescate.blancos().next();
        let baja = blanco.and_then(|blanco| rescate.recibir_disparo(blanco.centro, 0.5));
        derribados += usize::from(baja.is_some_and(|baja| baja.suceso.es_derribo()));
    }
    assert_eq!(derribados, 3);
    assert_eq!(volar(&mut rescate, 0.1), [Suceso::MateoSalvado]);
    assert!(!rescate.esta_en_curso());
    volar(&mut rescate, 4.0);
    let nave = rescate.nave().unwrap_or_default().w_axis;
    assert!(nave.z < 0.0 && nave.z > -16.0, "{nave}");
    assert_eq!(volar(&mut rescate, 7.0), [Suceso::MateoSeDespide]);
}

#[test]
fn los_perseguidores_quedan_entre_la_nave_y_mateo() {
    let mut rescate = Rescate::default();
    rescate.empezar();
    volar(&mut rescate, 5.0);
    let mateo = rescate.nave().unwrap_or_default().w_axis.z;
    for blanco in rescate.blancos() {
        assert!(blanco.centro.z < -25.0 && blanco.centro.z > mateo + 10.0);
    }
}
