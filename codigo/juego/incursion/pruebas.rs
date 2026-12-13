use glam::Vec2;

use super::contrato::{
    ActoInterior, LIMITE_DE_LA_CAMARA, LIMITE_DEL_CONDUCTO, VELOCIDAD_EN_LA_CAMARA,
};
use super::maquina::Incursion;
use crate::juego::cosechadora::Etapa;
use crate::juego::nave::LIMITE_DEL_CAMPO;
use crate::juego::nivel::Sector;
use crate::juego::persecucion::CAMPO_VISUAL_MAXIMO;
use crate::juego::piloto_de_ensayo::{Destreza, Piloto};
use crate::juego::simulacion::Simulacion;
use crate::juego::sucesos::Suceso;
use crate::motor::Entrada;

const CUADRO: f32 = 1.0 / 60.0;
const TOPE_DE_SEGUNDOS: u32 = 120;

fn recorrer(simulacion: &mut Simulacion, piloto: &mut Piloto) -> (Vec<ActoInterior>, Vec<Suceso>) {
    let mut actos = vec![simulacion.incursion.acto()];
    let mut vistos = Vec::new();
    for _ in 0..TOPE_DE_SEGUNDOS * 60 {
        let entrada = piloto.pilotar(simulacion, CUADRO);
        let sucesos = simulacion.avanzar(&entrada, CUADRO);
        vistos.extend(sucesos.iter().copied());
        let acto = simulacion.incursion.acto();
        if actos.last() != Some(&acto) {
            actos.push(acto);
        }
        let campo = simulacion.camara().campo_visual.to_degrees();
        assert!(campo <= CAMPO_VISUAL_MAXIMO + 0.01);
        let paredes = simulacion.tunel.paneles(true).count();
        assert!(!simulacion.incursion.en_interior() || paredes > 20);
        if simulacion.nivel.esta_terminado() {
            break;
        }
    }
    (actos, vistos)
}

#[test]
fn desde_la_boca_se_llega_al_final_pasando_por_todos_los_actos() {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Succion, 0.0);
    assert_eq!(simulacion.incursion.acto(), ActoInterior::Succion);
    let mut piloto = Piloto::nuevo(Destreza::Habil, 7);
    let (actos, sucesos) = recorrer(&mut simulacion, &mut piloto);
    assert_eq!(
        actos,
        [
            ActoInterior::Succion,
            ActoInterior::Conducto,
            ActoInterior::Camara,
            ActoInterior::Fuga,
            ActoInterior::Inactivo,
        ]
    );
    let orden = [
        Suceso::IncursionIniciada,
        Suceso::CamaraDeCarga,
        Suceso::AvisoAnexoTres,
        Suceso::CompuertaDeFuga,
        Suceso::CosechadoraVencida,
    ];
    let posiciones = orden.map(|buscado| sucesos.iter().position(|suceso| *suceso == buscado));
    assert!(posiciones.iter().all(Option::is_some));
    assert!(posiciones.windows(2).all(|pareja| pareja[0] < pareja[1]));
    assert!(!sucesos.contains(&Suceso::NaveDerribada));
    assert_eq!(simulacion.nivel.sector(), Sector::Final);
    assert_eq!(
        simulacion.amenazas.etapa_de_la_cosechadora(),
        Etapa::Retirada
    );
    assert_eq!(simulacion.tunel.paneles(true).count(), 0);
}

#[test]
fn la_succion_protege_a_cobre_y_la_boca_llena_el_conducto() {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Succion, 0.0);
    while simulacion.incursion.acto() == ActoInterior::Succion {
        simulacion.tiros_enemigos.lanzar(
            simulacion.nave.posicion().extend(-2.0),
            glam::Vec3::Z * 40.0,
        );
        simulacion.avanzar(&Entrada::default(), CUADRO);
        assert_eq!(simulacion.nave.casco_restante(), 1.0);
    }
    assert_eq!(simulacion.nivel.sector(), Sector::Incursion);
    assert_eq!(
        simulacion.amenazas.etapa_de_la_cosechadora(),
        Etapa::Interior
    );
    assert!(simulacion.tunel.paneles(true).count() > 20);
    assert_eq!(simulacion.silos.transformaciones().count(), 0);
}

#[test]
fn al_caer_dentro_se_reaparece_en_la_boca() {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Camara, 0.5);
    simulacion.fijar_efectos_de_velocidad(false);
    for _ in 0..TOPE_DE_SEGUNDOS * 60 {
        if simulacion.nave.esta_derribada() {
            break;
        }
        simulacion.nave.recibir_golpe(Vec2::X);
        simulacion.avanzar(&Entrada::default(), CUADRO);
    }
    assert!(simulacion.nave.esta_derribada());
    for _ in 0..TOPE_DE_SEGUNDOS * 60 {
        simulacion.avanzar(&Entrada::default(), CUADRO);
        if !simulacion.nave.esta_derribada() {
            break;
        }
    }
    assert!(!simulacion.nave.esta_derribada());
    assert_eq!(simulacion.nivel.sector(), Sector::Incursion);
    assert_eq!(simulacion.incursion.acto(), ActoInterior::Conducto);
    assert!(simulacion.tunel.paneles(true).count() > 20);
    assert!(!simulacion.efectos_de_velocidad);
}

#[test]
fn sin_efectos_de_velocidad_no_hay_campo_extra_ni_lineas() {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Fuga, 2.0);
    simulacion.fijar_efectos_de_velocidad(false);
    for _ in 0..120 {
        simulacion.avanzar(&Entrada::default(), CUADRO);
    }
    let mut interfaz = crate::motor::Interfaz::default();
    simulacion.anotar_efectos_en(&mut interfaz);
    assert_eq!(interfaz.lineas_de_velocidad, 0.0);
    let reposo = simulacion.persecucion.camara(0.0).campo_visual;
    assert!((simulacion.camara().campo_visual - reposo).abs() < 0.01);
}

#[test]
fn cada_acto_fija_su_limite_y_su_ritmo() {
    let mut incursion = Incursion::nueva();
    assert_eq!(incursion.limite_de_vuelo(), LIMITE_DEL_CAMPO);
    assert_eq!(incursion.ajustar_avance(70.0), 70.0);
    incursion.iniciar_succion();
    assert!(incursion.protege_a_la_nave());
    assert!(!incursion.en_interior());
    incursion.acto = ActoInterior::Conducto;
    assert_eq!(incursion.limite_de_vuelo(), LIMITE_DEL_CONDUCTO);
    incursion.acto = ActoInterior::Camara;
    incursion.tiempo_en_acto = 10.0;
    assert_eq!(incursion.limite_de_vuelo(), LIMITE_DE_LA_CAMARA);
    assert_eq!(incursion.ajustar_avance(150.0), VELOCIDAD_EN_LA_CAMARA);
    incursion.acto = ActoInterior::Fuga;
    assert!(incursion.ajustar_avance(70.0) >= 150.0);
    assert!(incursion.en_interior());
}
