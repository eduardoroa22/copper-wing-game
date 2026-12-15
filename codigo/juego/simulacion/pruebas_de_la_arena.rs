use glam::Vec3;

use super::Simulacion;
use crate::juego::arena::InicioDeArena;
use crate::juego::nivel::Sector;
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Tecla};

const CUADRO: f32 = 1.0 / 60.0;

fn volar(simulacion: &mut Simulacion, segundos: f32) -> Vec<Suceso> {
    let entrada = Entrada::default();
    (0..(segundos / CUADRO) as u32)
        .flat_map(|_| simulacion.avanzar(&entrada, CUADRO))
        .collect()
}

fn tocar(simulacion: &mut Simulacion, tecla: Tecla) -> Vec<Suceso> {
    let mut entrada = Entrada::default();
    entrada.pulsar(tecla);
    simulacion.avanzar(&entrada, CUADRO)
}

#[test]
fn el_doble_derrape_hace_un_sacacorchos_tambien_sobre_rieles() {
    let mut simulacion = Simulacion::empezar(crate::juego::nivel::Nivel::nuevo(true));
    assert!(tocar(&mut simulacion, Tecla::KeyE).contains(&Suceso::Derrape));
    volar(&mut simulacion, 0.1);
    let sucesos = tocar(&mut simulacion, Tecla::KeyE);
    assert!(sucesos.contains(&Suceso::Sacacorchos) && !sucesos.contains(&Suceso::Derrape));
    let lugar = simulacion.nave.posicion().extend(0.0);
    simulacion
        .tiros_enemigos
        .lanzar(lugar + Vec3::new(0.0, 0.0, -8.0), Vec3::Z * 90.0);
    let sucesos = volar(&mut simulacion, 0.3);
    assert!(sucesos.contains(&Suceso::TiroDesviado));
    assert!(!sucesos.contains(&Suceso::GolpeALaNave));
    volar(&mut simulacion, 0.4);
    assert!(
        simulacion
            .tiros_enemigos
            .trazos()
            .all(|(lugar, _)| lugar.z < -8.0)
    );
}

#[test]
fn la_media_vuelta_solo_existe_en_campo_abierto() {
    let mut simulacion = Simulacion::nueva();
    assert!(!tocar(&mut simulacion, Tecla::KeyC).contains(&Suceso::VueltaEnU));
    let mut simulacion = Simulacion::desde_la_arena(InicioDeArena::Riel);
    assert!(!tocar(&mut simulacion, Tecla::KeyC).contains(&Suceso::VueltaEnU));
    let sucesos = volar(&mut simulacion, 9.0);
    assert!(sucesos.contains(&Suceso::ArenaAbierta));
    assert!(tocar(&mut simulacion, Tecla::KeyC).contains(&Suceso::VueltaEnU));
}

#[test]
fn caer_en_la_arena_devuelve_a_su_entrada() {
    let mut simulacion = Simulacion::desde_la_arena(InicioDeArena::Riel);
    volar(&mut simulacion, 8.0);
    simulacion.reiniciar();
    assert_eq!(simulacion.nivel.sector(), Sector::Arena);
    assert!(simulacion.vuela_en_la_arena());
    assert!(volar(&mut simulacion, 2.0).contains(&Suceso::ArenaAbierta));
}

#[test]
fn en_campo_abierto_el_laser_sigue_el_rumbo_de_la_nave() {
    let mut simulacion = Simulacion::desde_la_arena(InicioDeArena::Riel);
    volar(&mut simulacion, 8.0);
    let mut entrada = Entrada::default();
    entrada.pulsar(Tecla::KeyD);
    entrada.pulsar(Tecla::Space);
    for _ in 0..40 {
        simulacion.avanzar(&entrada, CUADRO);
        entrada.cerrar_cuadro();
    }
    let rayos: Vec<_> = simulacion.arsenal.rayos().collect();
    assert!(!rayos.is_empty());
    let adelantados = rayos.iter().filter(|(lugar, _)| lugar.z < -5.0).count();
    assert!(adelantados * 2 >= rayos.len());
    assert!(simulacion.nave.posicion().length() < 12.0);
}
