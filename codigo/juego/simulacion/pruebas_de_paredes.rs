use glam::{Vec2, Vec4Swizzles};

use super::{Nivel, Sector, Simulacion};
use crate::juego::incursion::ActoInterior;
use crate::juego::maniobra::Maniobra;
use crate::motor::{Entrada, Tecla};

const CUADRO: f32 = 1.0 / 60.0;
const SALTO_MAXIMO: f32 = 1.0;
const MEDIA_ENVERGADURA: f32 = 1.4;
const DIAGONALES: [Vec2; 4] = [
    Vec2::new(1.0, 1.0),
    Vec2::new(-1.0, 1.0),
    Vec2::new(-1.0, -1.0),
    Vec2::new(1.0, -1.0),
];
const DE_LADO: [Vec2; 4] = [
    Vec2::new(1.0, 0.3),
    Vec2::new(-1.0, -0.3),
    Vec2::new(0.4, 1.0),
    Vec2::new(-0.4, -1.0),
];

fn holgura_con_la_pared(simulacion: &Simulacion) -> f32 {
    let nave = simulacion.nave.posicion();
    let paneles = simulacion
        .tunel
        .paneles(true)
        .chain(simulacion.tunel.paneles(false));
    paneles
        .filter(|panel| panel.w_axis.z.abs() <= panel.z_axis.z * 0.5)
        .map(|panel| {
            let hacia_dentro = panel.y_axis.xy().normalize();
            let grosor = panel.y_axis.length();
            (nave - panel.w_axis.xy()).dot(hacia_dentro) - grosor * 0.5
        })
        .fold(f32::INFINITY, f32::min)
}

fn empujar_contra_la_pared(mut simulacion: Simulacion, rumbo: Vec2, segundos: f32) -> f32 {
    let mut entrada = Entrada::default();
    entrada.mover_palanca(Some(rumbo.x), Some(rumbo.y));
    let derrape = if rumbo.x > 0.0 {
        Tecla::KeyE
    } else {
        Tecla::KeyQ
    };
    let mut menor = f32::INFINITY;
    for cuadro in 0..(segundos / CUADRO) as u32 {
        if cuadro % 90 == 0 {
            entrada.pulsar(derrape);
        } else {
            entrada.soltar(derrape);
        }
        simulacion.nave.reparar();
        simulacion.avanzar(&entrada, CUADRO);
        entrada.cerrar_cuadro();
        menor = menor.min(holgura_con_la_pared(&simulacion));
    }
    menor
}

#[test]
fn la_nave_no_atraviesa_las_paredes_de_los_silos() {
    for rumbo in DIAGONALES.into_iter().chain(DE_LADO) {
        let simulacion = Simulacion::empezar(Nivel::desde(Sector::Silos));
        let holgura = empujar_contra_la_pared(simulacion, rumbo, 30.0);
        assert!(
            holgura >= MEDIA_ENVERGADURA,
            "rumbo {rumbo}: holgura {holgura}"
        );
    }
}

#[test]
fn la_nave_no_atraviesa_las_paredes_de_la_cosechadora() {
    for acto in [
        ActoInterior::Conducto,
        ActoInterior::Camara,
        ActoInterior::Fuga,
    ] {
        for rumbo in DIAGONALES.into_iter().chain(DE_LADO) {
            let simulacion = Simulacion::desde_la_incursion(acto, 0.0);
            let holgura = empujar_contra_la_pared(simulacion, rumbo, 60.0);
            assert!(
                holgura >= MEDIA_ENVERGADURA,
                "{acto:?}, rumbo {rumbo}: holgura {holgura}"
            );
        }
    }
}

fn mayor_salto(mut simulacion: Simulacion, rumbo: Vec2, segundos: f32) -> f32 {
    let mut entrada = Entrada::default();
    entrada.mover_palanca(Some(rumbo.x), Some(rumbo.y));
    let mut mayor: f32 = 0.0;
    for _ in 0..(segundos / CUADRO) as u32 {
        let antes = simulacion.nave.posicion();
        simulacion.nave.reparar();
        simulacion.avanzar(&entrada, CUADRO);
        mayor = mayor.max(antes.distance(simulacion.nave.posicion()));
    }
    mayor
}

#[test]
fn las_paredes_se_estrechan_sin_dar_tirones() {
    for rumbo in DIAGONALES.into_iter().chain(DE_LADO) {
        let silos = Simulacion::empezar(Nivel::desde(Sector::Silos));
        let salto = mayor_salto(silos, rumbo, 30.0);
        assert!(salto < SALTO_MAXIMO, "silos, rumbo {rumbo}: salto {salto}");
        let boca = Simulacion::desde_la_incursion(ActoInterior::Succion, 0.0);
        let salto = mayor_salto(boca, rumbo, 70.0);
        assert!(salto < SALTO_MAXIMO, "boca, rumbo {rumbo}: salto {salto}");
    }
}

#[test]
fn el_looping_y_el_picado_no_atraviesan_las_paredes_de_los_silos() {
    for (numero, rumbo) in DIAGONALES.into_iter().enumerate() {
        let mut simulacion = Simulacion::empezar(Nivel::desde(Sector::Silos));
        let mut entrada = Entrada::default();
        entrada.mover_palanca(Some(rumbo.x), Some(rumbo.y));
        let maniobra = if numero % 2 == 0 {
            Maniobra::Looping
        } else {
            Maniobra::Picado
        };
        let mut menor = f32::INFINITY;
        for _ in 0..(20.0 / CUADRO) as u32 {
            simulacion.nave.reparar();
            simulacion.nave.maniobrar(maniobra);
            simulacion.avanzar(&entrada, CUADRO);
            menor = menor.min(holgura_con_la_pared(&simulacion));
        }
        assert!(menor >= MEDIA_ENVERGADURA, "rumbo {rumbo}: holgura {menor}");
    }
}
