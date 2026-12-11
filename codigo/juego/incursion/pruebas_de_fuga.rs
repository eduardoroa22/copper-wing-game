use glam::Vec2;

use super::aviso::AvisoAnexoTres;
use super::contrato::{DURACION_DE_LA_FUGA, PasoDeIncursion};
use super::fuga::FugaInterior;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::recolectables::Recolectables;

#[test]
fn la_fuga_abre_la_salida_poco_a_poco_y_termina_a_tiempo() {
    let mut fuga = FugaInterior::default();
    assert_eq!(fuga.apertura_de_salida(), 0.0);
    fuga.activar();
    let mut disparos = Proyectiles::nuevos(0.4, 2.0, 1.0);
    let mut recolectables = Recolectables::nuevos();
    let mut sucesos = Vec::new();
    let mut anterior = 0.0;
    let cuadros = (DURACION_DE_LA_FUGA * 60.0) as u32 + 2;
    for _ in 0..cuadros {
        fuga.actualizar(&mut PasoDeIncursion {
            delta: 1.0 / 60.0,
            velocidad_de_avance: 150.0,
            posicion_de_nave: Vec2::ZERO,
            trampa: None,
            disparos: &mut disparos,
            recolectables: &mut recolectables,
            sucesos: &mut sucesos,
        });
        assert!(fuga.apertura_de_salida() >= anterior);
        anterior = fuga.apertura_de_salida();
    }
    assert!(fuga.termino());
    assert_eq!(anterior, 1.0);
    assert!(fuga.evaluar_choque(glam::Vec3::ZERO, 50.0).is_none());
}

#[test]
fn el_aviso_aun_no_secuestra_la_pantalla() {
    let mut aviso = AvisoAnexoTres::default();
    aviso.activar();
    let mut disparos = Proyectiles::nuevos(0.4, 2.0, 1.0);
    let mut recolectables = Recolectables::nuevos();
    let mut sucesos = Vec::new();
    aviso.actualizar(&mut PasoDeIncursion {
        delta: 1.0,
        velocidad_de_avance: 150.0,
        posicion_de_nave: Vec2::ZERO,
        trampa: None,
        disparos: &mut disparos,
        recolectables: &mut recolectables,
        sucesos: &mut sucesos,
    });
    assert!(aviso.secuestro().is_none());
    assert!(sucesos.is_empty());
}
