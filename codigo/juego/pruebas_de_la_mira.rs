use glam::{Vec2, Vec3};

use super::{
    EstadoDeLaMira, hay_blanco_en_la_linea, pulso_del_sobrecalentamiento, retroceso_amortiguado,
};
use crate::juego::amenazas::Blanco;
use crate::juego::arsenal::{linea_de_tiro, trayectoria_asistida};
use crate::juego::morro::{LineaDeTiro, Morro, mando_para_apuntar};
use crate::juego::simulacion::Simulacion;
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Interfaz, Tecla};

const CUADRO: f32 = 1.0 / 60.0;
const AVANCE: f32 = 70.0;

fn blanco(centro: Vec3, velocidad: Vec3, radio: f32) -> Blanco {
    Blanco {
        centro,
        velocidad,
        radio,
    }
}

fn segador(x: f32, z: f32) -> Blanco {
    blanco(Vec3::new(x, 0.0, z), Vec3::new(0.0, 0.0, AVANCE), 2.0)
}

fn recta() -> LineaDeTiro {
    LineaDeTiro {
        origen: Vec3::ZERO,
        rumbo: Vec3::NEG_Z,
    }
}

fn morro_hacia(desvio_por_metro: Vec2) -> Morro {
    let mut morro = Morro::default();
    for _ in 0..120 {
        morro.actualizar(mando_para_apuntar(desvio_por_metro), Vec2::ZERO, CUADRO);
    }
    morro
}

fn apuntar_durante(mira: &mut EstadoDeLaMira, blancos: &[Blanco], cuadros: u32) {
    for _ in 0..cuadros {
        mira.apuntar(recta(), blancos, CUADRO);
    }
}

#[test]
fn ve_al_segador_de_frente_y_no_al_de_al_lado_ni_al_lejano() {
    let linea = |blancos: &[Blanco]| hay_blanco_en_la_linea(recta(), blancos, 0.3);
    assert!(linea(&[segador(0.0, -200.0)]));
    assert!(linea(&[segador(0.0, -400.0)]));
    assert!(linea(&[segador(6.0, -200.0)]));
    assert!(!linea(&[segador(16.0, -200.0)]));
    assert!(!linea(&[segador(0.0, -600.0)]));
    assert!(!linea(&[segador(0.0, 5.0)]));
}

#[test]
fn adelanta_el_tiro_al_fumigador_que_cruza() {
    let cruzando = blanco(
        Vec3::new(-14.0, 0.0, -110.0),
        Vec3::new(30.0, 0.0, 0.0),
        4.0,
    );
    let quieto = Blanco {
        velocidad: Vec3::ZERO,
        ..cruzando
    };
    assert!(hay_blanco_en_la_linea(recta(), &[cruzando], 0.3));
    assert!(!hay_blanco_en_la_linea(recta(), &[quieto], 0.3));
}

#[test]
fn la_alerta_entra_en_menos_de_cien_milisegundos_y_tiene_histeresis() {
    let mut mira = EstadoDeLaMira::default();
    let en_el_borde = [segador(10.9, -200.0)];
    apuntar_durante(&mut mira, &en_el_borde, 10);
    assert_eq!(mira.alerta, 0.0);
    apuntar_durante(&mut mira, &[segador(0.0, -200.0)], 5);
    assert_eq!(mira.alerta, 1.0);
    apuntar_durante(&mut mira, &en_el_borde, 30);
    assert_eq!(mira.alerta, 1.0);
    apuntar_durante(&mut mira, &[segador(11.9, -200.0)], 10);
    assert_eq!(mira.alerta, 0.0);
    apuntar_durante(&mut mira, &en_el_borde, 10);
    assert_eq!(mira.alerta, 0.0);
}

#[test]
fn el_acierto_dura_ochenta_milisegundos_y_el_derribo_mas() {
    let simulacion = Simulacion::nueva();
    let mut mira = EstadoDeLaMira::default();
    mira.actualizar(&[Suceso::ImpactoEnJefe], &simulacion, CUADRO);
    assert_eq!((mira.acierto, mira.hay_derribo), (1.0, false));
    for _ in 0..5 {
        mira.actualizar(&[], &simulacion, CUADRO);
    }
    assert_eq!(mira.acierto, 0.0);
    mira.actualizar(
        &[Suceso::Disparo, Suceso::SegadorDerribado],
        &simulacion,
        CUADRO,
    );
    assert_eq!((mira.acierto, mira.hay_derribo), (1.0, true));
    for _ in 0..5 {
        mira.actualizar(&[], &simulacion, CUADRO);
    }
    assert!(mira.acierto > 0.0 && mira.hay_derribo);
    for _ in 0..4 {
        mira.actualizar(&[], &simulacion, CUADRO);
    }
    assert_eq!((mira.acierto, mira.hay_derribo), (0.0, false));
    mira.actualizar(&[Suceso::CascoBlindado], &simulacion, CUADRO);
    assert_eq!(mira.acierto, 0.0);
}

#[test]
fn el_retroceso_abre_rebota_hacia_dentro_y_se_asienta() {
    assert!((retroceso_amortiguado(0.0) - 1.0).abs() < 1e-6);
    let minimo = (0..300)
        .map(|milisegundo| retroceso_amortiguado(milisegundo as f32 / 1000.0))
        .fold(f32::MAX, f32::min);
    assert!((-0.17..-0.10).contains(&minimo));
    assert!(retroceso_amortiguado(0.12).abs() < 0.05);
    assert_eq!(retroceso_amortiguado(0.31), 0.0);
}

#[test]
fn la_mira_va_delante_de_la_nave_a_dos_profundidades() {
    let simulacion = Simulacion::nueva();
    let mut mira = EstadoDeLaMira::default();
    mira.actualizar(&[Suceso::Disparo], &simulacion, CUADRO);
    let mut interfaz = Interfaz::default();
    mira.anotar_en(&mut interfaz, &simulacion);
    let anotada = interfaz.mira.expect("la nave vuela, la mira se ve");
    let linea = simulacion.nave.posicion() - Vec2::new(0.0, 0.1);
    assert!(anotada.cercana.abs_diff_eq(linea.extend(-30.0), 1e-5));
    assert!(anotada.lejana.abs_diff_eq(linea.extend(-80.0), 1e-5));
    assert_eq!(anotada.retroceso, 1.0);
}

#[test]
fn los_dos_laseres_convergen_sobre_la_linea_de_tiro() {
    let nave = Vec3::new(10.0, 5.0, 0.0);
    for morro in [Morro::default(), morro_hacia(Vec2::new(-0.3, 0.2))] {
        let linea = linea_de_tiro(nave, morro);
        for lado in [-1.0, 1.0] {
            let (salida, velocidad) = trayectoria_asistida(nave, morro, lado, None);
            assert!((velocidad.length() - 240.0).abs() < 1e-3);
            for profundidad in [30.0, 80.0, 350.0] {
                let vuelo = (-profundidad - salida.z) / velocidad.z;
                assert!(vuelo > 0.0 && vuelo <= 1.7);
                let paso = (salida + velocidad * vuelo).truncate();
                let en_la_linea = linea.punto_a(profundidad).truncate();
                assert!(paso.distance(en_la_linea) < 1.05);
                if profundidad > 50.0 {
                    assert!(paso.distance(en_la_linea) < 0.8);
                }
            }
        }
    }
}

#[test]
fn el_laser_sale_en_la_direccion_del_morro() {
    let morro = morro_hacia(Vec2::new(0.35, 0.25));
    let rumbo = morro.rumbo();
    assert!(rumbo.x > 0.3 && rumbo.y > 0.2);
    for lado in [-1.0, 1.0] {
        let (_, velocidad) = trayectoria_asistida(Vec3::ZERO, morro, lado, None);
        assert!(velocidad.normalize().dot(rumbo) > 0.999);
    }
    let (salida, _) = trayectoria_asistida(Vec3::ZERO, morro, 1.0, None);
    assert!(salida.x > 0.9);
}

#[test]
fn derriba_al_segador_que_vuela_mas_alto_sin_subir_a_su_altura() {
    let alto = segador(0.0, -95.0);
    let alto = Blanco {
        centro: alto.centro + Vec3::Y * 15.0,
        ..alto
    };
    let recto = linea_de_tiro(Vec3::ZERO, Morro::default());
    assert!(!hay_blanco_en_la_linea(recto, &[alto], 0.3));
    let vuelo = 95.0 / (240.0 + AVANCE);
    let cabeceo = morro_hacia(Vec2::new(0.0, 15.1 / (95.0 - AVANCE * vuelo)));
    let inclinada = linea_de_tiro(Vec3::ZERO, cabeceo);
    assert!(hay_blanco_en_la_linea(inclinada, &[alto], 0.3));
    assert!(!hay_blanco_en_la_linea(
        inclinada,
        &[segador(0.0, -95.0)],
        0.3
    ));
}

#[test]
fn la_mira_sube_por_encima_de_la_nave_al_subir() {
    let mut simulacion = Simulacion::nueva();
    let mut entrada = Entrada::default();
    entrada.pulsar(Tecla::KeyW);
    entrada.pulsar(Tecla::KeyA);
    for _ in 0..20 {
        simulacion.avanzar(&entrada, CUADRO);
    }
    let mut mira = EstadoDeLaMira::default();
    mira.actualizar(&[], &simulacion, CUADRO);
    let mut interfaz = Interfaz::default();
    mira.anotar_en(&mut interfaz, &simulacion);
    let anotada = interfaz.mira.expect("la nave vuela, la mira se ve");
    let nave = simulacion.nave.posicion();
    assert!(anotada.cercana.y > nave.y + 10.0 && anotada.cercana.x < nave.x - 12.0);
    assert!(anotada.lejana.y > anotada.cercana.y + 18.0);
    assert!(anotada.lejana.x < anotada.cercana.x - 22.0);
}

#[test]
fn el_pulso_del_sobrecalentamiento_lleva_su_propio_reloj() {
    let mut mira = EstadoDeLaMira::default();
    mira.contar_el_sobrecalentamiento(true, CUADRO);
    assert_eq!(mira.desde_el_sobrecalentamiento, Some(0.0));
    for _ in 0..15 {
        mira.contar_el_sobrecalentamiento(true, CUADRO);
    }
    let tiempo = mira.desde_el_sobrecalentamiento.unwrap_or_default();
    assert!((tiempo - 0.25).abs() < 1e-4);
    mira.contar_el_sobrecalentamiento(false, CUADRO);
    assert_eq!(mira.desde_el_sobrecalentamiento, None);
    assert!((pulso_del_sobrecalentamiento(0.0) - 1.0).abs() < 1e-5);
    assert!((pulso_del_sobrecalentamiento(0.125) - 0.55).abs() < 1e-5);
}
