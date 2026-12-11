use glam::{Vec2, Vec3};

use super::cosechadora::{Cosechadora, Etapa};
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;

fn avanzar(cosechadora: &mut Cosechadora, disparos: &mut Proyectiles, segundos: f32) {
    for _ in 0..(segundos / CUADRO) as u32 {
        cosechadora.actualizar(CUADRO, Vec2::ZERO, disparos);
    }
}

fn en_combate() -> (Cosechadora, Proyectiles) {
    let mut cosechadora = Cosechadora::nueva();
    let mut disparos = Proyectiles::nuevos(0.4, 2.0, 60.0);
    cosechadora.convocar(0);
    avanzar(&mut cosechadora, &mut disparos, 5.2);
    (cosechadora, disparos)
}

fn golpear_hasta_cambiar(cosechadora: &mut Cosechadora) -> Vec<Suceso> {
    let etapa = cosechadora.etapa();
    let mut sucesos = Vec::new();
    for _ in 0..1000 {
        let Some(lugar) = cosechadora
            .puntos_debiles()
            .first()
            .map(|debil| debil.lugar)
        else {
            break;
        };
        sucesos.extend(
            cosechadora
                .recibir_disparo(lugar, 0.5)
                .map(|baja| baja.suceso),
        );
        if cosechadora.etapa() != etapa {
            break;
        }
    }
    sucesos
}

#[test]
fn lejana_no_recibe_disparos() {
    let mut cosechadora = Cosechadora::nueva();
    assert!(cosechadora.recibir_disparo(Vec3::ZERO, 500.0).is_none());
    assert_eq!(cosechadora.vida_restante(), 0.0);
}

#[test]
fn al_llegar_abre_dos_compuertas() {
    let (cosechadora, _) = en_combate();
    assert_eq!(cosechadora.etapa(), Etapa::Compuertas);
    assert_eq!(cosechadora.puntos_debiles().len(), 2);
    assert_eq!(cosechadora.vida_restante(), 1.0);
}

#[test]
fn el_casco_detiene_los_disparos_fuera_de_los_puntos_debiles() {
    let (mut cosechadora, _) = en_combate();
    let centro_del_casco = Vec3::new(0.0, 20.0, -130.0);
    let baja = cosechadora.recibir_disparo(centro_del_casco, 0.5);
    assert_eq!(baja.map(|baja| baja.suceso), Some(Suceso::CascoBlindado));
    assert_eq!(cosechadora.vida_restante(), 1.0);
    assert!(
        cosechadora
            .recibir_disparo(Vec3::new(0.0, 20.0, -60.0), 0.5)
            .is_none()
    );
}

#[test]
fn las_dos_fases_abren_la_boca_y_la_cosechadora_se_traga_a_cobre() {
    let (mut cosechadora, mut disparos) = en_combate();
    let compuertas = golpear_hasta_cambiar(&mut cosechadora);
    let rotas = compuertas
        .iter()
        .filter(|suceso| **suceso == Suceso::PuntoDebilRoto);
    assert_eq!(rotas.count(), 2);
    assert_eq!(cosechadora.etapa(), Etapa::Tambor);
    let tambor = golpear_hasta_cambiar(&mut cosechadora);
    assert_eq!(tambor.last(), Some(&Suceso::BocaAbierta));
    assert_eq!(cosechadora.etapa(), Etapa::Succion);
    assert!(cosechadora.puntos_debiles().is_empty());
    assert!(cosechadora.recibir_disparo(Vec3::ZERO, 500.0).is_none());
    let antes = cosechadora.transformacion(Vec2::ZERO);
    avanzar(&mut cosechadora, &mut disparos, 6.0);
    let despues = cosechadora.transformacion(Vec2::ZERO);
    assert!(despues.w_axis.z > antes.w_axis.z);
    assert!(despues.x_axis.length() > antes.x_axis.length());
    assert_eq!(cosechadora.etapa(), Etapa::Succion);
    cosechadora.tragar();
    assert_eq!(cosechadora.etapa(), Etapa::Interior);
    cosechadora.retirarse();
    avanzar(&mut cosechadora, &mut disparos, 8.5);
    assert_eq!(cosechadora.etapa(), Etapa::Lejana);
}

#[test]
fn el_tambor_dispara() {
    let (mut cosechadora, mut disparos) = en_combate();
    avanzar(&mut cosechadora, &mut disparos, 4.0);
    assert_eq!(disparos.transformaciones().count(), 0);
    golpear_hasta_cambiar(&mut cosechadora);
    avanzar(&mut cosechadora, &mut disparos, 2.0);
    assert_eq!(disparos.transformaciones().count(), 5);
}
