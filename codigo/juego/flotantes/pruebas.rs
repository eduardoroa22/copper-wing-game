use glam::{Vec2, Vec3};

use super::trasplantadora::Trasplantadora;
use super::{Faena, Flotantes};
use crate::juego::arrozal::NIVEL_DEL_AGUA;
use crate::juego::minas::Minas;
use crate::juego::nave::LIMITE_DEL_CAMPO;
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const AVANCE: f32 = 70.0;

fn trabajar(flotantes: &mut Flotantes, minas: &mut Minas, segundos: f32) {
    for _ in 0..(segundos / CUADRO) as u32 {
        minas.actualizar(CUADRO, AVANCE, false, &mut Vec::new());
        flotantes.actualizar(Faena {
            delta: CUADRO,
            avance: AVANCE,
            trampa: None,
            minas,
            sucesos: &mut Vec::new(),
        });
    }
}

fn romper(flotantes: &mut Flotantes) -> Vec<Suceso> {
    let mut sucesos = Vec::new();
    loop {
        let centro = flotantes.blancos().next().map(|blanco| blanco.centro);
        let baja = centro.and_then(|centro| flotantes.recibir_disparo(centro, 0.5));
        let Some(baja) = baja else {
            break;
        };
        sucesos.push(baja.suceso);
    }
    sucesos
}

fn campo() -> (Flotantes, Minas) {
    let mut flotantes = Flotantes::default();
    flotantes.flotar_en(NIVEL_DEL_AGUA);
    (flotantes, Minas::nuevas())
}

#[test]
fn la_trasplantadora_siembra_hileras_al_alcance_de_la_nave_y_deja_por_donde_pasar() {
    let (mut flotantes, mut minas) = campo();
    flotantes.lanzar_trasplantadora(Vec2::ZERO);
    trabajar(&mut flotantes, &mut minas, 5.2);
    assert!(minas.lugares().count() >= 5);
    for mina in minas.lugares() {
        assert!(mina.x.abs() <= LIMITE_DEL_CAMPO.x);
        assert!(mina.y > NIVEL_DEL_AGUA && mina.y < LIMITE_DEL_CAMPO.y);
    }
    let huecos: Vec<_> = Trasplantadora::huecos_por_surco().collect();
    assert_eq!(huecos, [1, 2, 0, 2]);
    let fin = romper(&mut flotantes).pop();
    assert_eq!(fin, Some(Suceso::TrasplantadoraDerribada));
    trabajar(&mut flotantes, &mut minas, 8.0);
    assert_eq!(minas.lugares().count(), 0);
}

#[test]
fn la_achicadora_seca_el_campo_hasta_que_se_rompe_y_suelta_un_chorro() {
    let (mut flotantes, mut minas) = campo();
    assert_eq!(flotantes.metros_achicados(), 0.0);
    flotantes.lanzar_achicadora(Vec2::new(6.0, 0.0));
    trabajar(&mut flotantes, &mut minas, 5.0);
    assert!(flotantes.metros_achicados() > 5.0);
    assert!(flotantes.puntos_del_chorro().is_empty());
    let fin = romper(&mut flotantes).pop();
    assert_eq!(fin, Some(Suceso::AchicadoraRota));
    assert_eq!(flotantes.metros_achicados(), 0.0);
    trabajar(&mut flotantes, &mut minas, 0.6);
    let puntos = flotantes.puntos_del_chorro();
    let cima = puntos
        .iter()
        .map(|(punto, _)| punto.y)
        .fold(f32::MIN, f32::max);
    assert!(cima > LIMITE_DEL_CAMPO.y - 7.0, "{cima}");
    trabajar(&mut flotantes, &mut minas, 4.0);
    assert!(flotantes.puntos_del_chorro().is_empty());
}

#[test]
fn atravesar_el_chorro_refresca_una_sola_vez() {
    let (mut flotantes, mut minas) = campo();
    flotantes.lanzar_achicadora(Vec2::ZERO);
    trabajar(&mut flotantes, &mut minas, 5.0);
    let bomba = flotantes.blancos().next();
    let columna = bomba.map_or(Vec3::ZERO, |blanco| blanco.centro).x;
    romper(&mut flotantes);
    let mut veces = 0;
    for _ in 0..200 {
        trabajar(&mut flotantes, &mut minas, CUADRO * 1.5);
        veces += u32::from(flotantes.moja_a(Vec2::new(columna, 0.0)));
    }
    assert_eq!(veces, 1);
}

#[test]
fn si_nadie_las_rompe_se_van_solas() {
    let (mut flotantes, mut minas) = campo();
    flotantes.lanzar_achicadora(Vec2::ZERO);
    flotantes.lanzar_trasplantadora(Vec2::ZERO);
    trabajar(&mut flotantes, &mut minas, 40.0);
    assert_eq!(flotantes.blancos().count(), 0);
    assert_eq!(flotantes.metros_achicados(), 0.0);
}
