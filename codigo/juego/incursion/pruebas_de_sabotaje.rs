use glam::{Vec2, Vec3};

use super::camara_de_carga::CamaraDeCarga;
use super::contrato::{ActoInterior, ESPERA_SIN_REGULADORES, PasoDeIncursion, TERMICO_NEUTRO};
use super::maquina::Incursion;
use super::obstaculos::ObstaculosInteriores;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::recolectables::Recolectables;
use crate::juego::sucesos::Suceso;

#[test]
fn sin_reguladores_la_camara_se_despeja_sola() {
    let mut camara = CamaraDeCarga::default();
    let mut disparos = Proyectiles::nuevos(0.4, 2.0, 1.0);
    let mut recolectables = Recolectables::nuevos();
    let mut sucesos = Vec::new();
    camara.activar();
    let cuadros = (ESPERA_SIN_REGULADORES * 60.0) as u32 + 2;
    for _ in 0..cuadros {
        camara.actualizar(&mut PasoDeIncursion {
            delta: 1.0 / 60.0,
            velocidad_de_avance: 22.0,
            posicion_de_nave: Vec2::ZERO,
            trampa: None,
            disparos: &mut disparos,
            recolectables: &mut recolectables,
            sucesos: &mut sucesos,
        });
    }
    assert!(camara.esta_despejada());
    assert_eq!(sucesos, [Suceso::AvisoAnexoTres]);
    assert!(!camara.pide_segadores());
}

#[test]
fn los_obstaculos_aun_no_chocan_ni_reciben_disparos() {
    let mut obstaculos = ObstaculosInteriores::default();
    assert!(obstaculos.evaluar_choque(Vec3::ZERO, 50.0).is_none());
    assert!(obstaculos.recibir_disparo(Vec3::ZERO, 50.0).is_none());
    assert_eq!(obstaculos.blancos().count(), 0);
}

#[test]
fn el_ambiente_termico_es_neutro_fuera_del_interior() {
    let mut incursion = Incursion::nueva();
    assert_eq!(incursion.ambiente_termico(), TERMICO_NEUTRO);
    incursion.iniciar_succion();
    assert_eq!(incursion.acto(), ActoInterior::Succion);
    assert_eq!(incursion.ambiente_termico(), TERMICO_NEUTRO);
}
