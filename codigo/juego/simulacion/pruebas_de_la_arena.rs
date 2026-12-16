use glam::{Vec2, Vec3};

use super::Simulacion;
use crate::juego::arena::InicioDeArena;
use crate::juego::nivel::Sector;
use crate::juego::piloto_de_ensayo::{Destreza, Piloto};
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
    let mut simulacion = Simulacion::empezar(crate::juego::nivel::Nivel::de(
        &crate::juego::nivel::Verdeluz,
        true,
    ));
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

#[test]
fn caer_ante_el_trillador_devuelve_al_comienzo_de_su_pelea() {
    let mut simulacion = Simulacion::desde_la_arena(InicioDeArena::Trillador);
    assert!(volar(&mut simulacion, 4.0).contains(&Suceso::JefeAparece));
    assert!(simulacion.hay_trillador() && simulacion.vida_del_jefe() > 0.9);
    simulacion.reiniciar();
    assert_eq!(simulacion.nivel.sector(), Sector::Arena);
    assert!(!simulacion.hay_trillador());
    let sucesos = volar(&mut simulacion, 4.0);
    assert!(sucesos.contains(&Suceso::JefeAparece));
    assert!(!sucesos.contains(&Suceso::SegadorDerribado));
    assert!(simulacion.hay_trillador());
}

#[test]
fn el_nivel_normal_pasa_por_el_campo_abierto_y_el_trillador_antes_de_los_silos() {
    let mut simulacion = Simulacion::empezar(crate::juego::nivel::Nivel::de(
        &crate::juego::nivel::Verdeluz,
        false,
    ));
    let mut piloto = Piloto::nuevo(Destreza::Habil, 1000);
    let mut vistos = Vec::new();
    let mut sectores = vec![Sector::Campos];
    for _ in 0..(260.0 / CUADRO) as u32 {
        let entrada = piloto.pilotar(&simulacion, CUADRO);
        vistos.extend(simulacion.avanzar(&entrada, CUADRO));
        let sector = simulacion.nivel.sector();
        if sectores.last() != Some(&sector) {
            sectores.push(sector);
        }
        if sector == Sector::Silos {
            break;
        }
    }
    assert_eq!(sectores, [Sector::Campos, Sector::Arena, Sector::Silos]);
    let orden = [
        Suceso::ArenaAbierta,
        Suceso::JefeAparece,
        Suceso::JefeDerribado,
        Suceso::ArenaDespejada,
        Suceso::ArenaCerrada,
    ];
    let momentos: Vec<Option<usize>> = orden
        .iter()
        .map(|suceso| vistos.iter().position(|otro| otro == suceso))
        .collect();
    assert!(momentos.iter().all(Option::is_some), "{momentos:?}");
    assert!(momentos.is_sorted(), "{momentos:?}");
}

#[test]
fn al_entrar_al_pelear_y_al_salir_la_nave_no_atraviesa_ninguna_terraza() {
    let inicios = [
        InicioDeArena::Riel,
        InicioDeArena::Nodriza,
        InicioDeArena::Salida,
    ];
    for (inicio, vuelo) in inicios
        .into_iter()
        .flat_map(|inicio| (0..8).map(move |vuelo| (inicio, vuelo)))
    {
        let mut simulacion = Simulacion::desde_la_arena(inicio);
        for cuadro in 0..(45.0 / CUADRO) as u32 {
            let momento = cuadro as f32 * CUADRO * 0.16 + vuelo as f32 * 1.7;
            let baja_en_picado = vuelo % 2 == 0;
            let subida = if baja_en_picado { -1.0 } else { momento.cos() };
            let giro = if vuelo % 3 == 0 {
                0.0
            } else {
                momento.sin() * 0.5
            };
            let mut entrada = Entrada::default();
            entrada.fijar_palanca(Vec2::new(giro, subida));
            if vuelo % 4 < 2 {
                entrada.pulsar(Tecla::ShiftLeft);
            }
            simulacion.avanzar(&entrada, CUADRO);
            let nave = simulacion.nave.posicion().extend(0.0);
            let Some(arena) = &simulacion.arena else {
                break;
            };
            assert!(
                !arena.es_tierra(nave),
                "{inicio:?}, vuelo {vuelo}, cuadro {cuadro}: dentro de una terraza"
            );
        }
    }
}
