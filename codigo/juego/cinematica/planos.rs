use std::f32::consts::TAU;

use glam::{Mat4, Vec3};

use super::Reparto;
use super::actuacion_de_ro::actuacion_de_ro;
use super::brujula::{forma_de_brujula, ojo_de_brujula};
use super::camaras::camara_en;
use super::despegue::poner_despegue;
use super::farol::luz_del_farol;
use super::guion::{
    INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA, INICIO_DEL_AVISO, SALIDA_DEL_ENJAMBRE,
};
use super::polvo_dorado::polvo_dorado;
use super::puestos::{TAMANIO_DE_COBRE, forma_de_ro, giro_de_cobre, lugar_de_cobre};
use super::sombras::sombras_de_contacto;
use crate::juego::escenario::forma_de_la_terraza;
use crate::motor::{Escena, Resalte, Resplandor};
use crate::utilidades::{Azar, avance_entre};

const TERRAZAS_LEJANAS: [(Vec3, Vec3); 6] = [
    (Vec3::new(-34.0, -9.0, -46.0), Vec3::new(26.0, 1.0, 18.0)),
    (Vec3::new(30.0, 4.0, -70.0), Vec3::new(30.0, 1.0, 20.0)),
    (Vec3::new(-12.0, 12.0, -112.0), Vec3::new(34.0, 1.2, 22.0)),
    (Vec3::new(52.0, -14.0, -128.0), Vec3::new(30.0, 1.2, 22.0)),
    (Vec3::new(-60.0, 2.0, -150.0), Vec3::new(36.0, 1.2, 24.0)),
    (Vec3::new(8.0, -20.0, -180.0), Vec3::new(40.0, 1.4, 26.0)),
];
const ESTIRAMIENTO_DE_LAS_TERRAZAS: f32 = 0.8;
const SEGADORES_DEL_ENJAMBRE: usize = 60;
const VELOCIDAD_DEL_ENJAMBRE: f32 = 55.0;
const TAMANIO_DE_SEGADOR: f32 = 4.0;
const TAMANIO_DE_LA_COSECHADORA: f32 = 320.0;
const LUGAR_DE_LA_COSECHADORA: Vec3 = Vec3::new(-10.0, 0.0, -450.0);
const ALTURA_INICIAL_DE_LA_COSECHADORA: f32 = -180.0;
const SUBIDA_DE_LA_COSECHADORA: f32 = 280.0;
const OJOS_DE_LA_COSECHADORA: [Vec3; 2] = [
    Vec3::new(0.055, 0.118, 0.375),
    Vec3::new(-0.055, 0.118, 0.375),
];
const RADIO_DE_LOS_OJOS: f32 = 5.5;
const HALO_DE_LOS_OJOS: [f32; 4] = [1.0, 0.08, 0.04, 0.0];
const NUCLEO_DE_LOS_OJOS: [f32; 3] = [1.0, 0.55, 0.4];
const ACERO_DE_LA_COSECHADORA: Resalte =
    Resalte::de_borde([1.0, 0.3, 0.06], 0.35).con_destello([0.05, 0.055, 0.07], 1.5);
const FIN_DEL_PARPADEO: f32 = 61.0;

pub fn componer_plano(escena: &mut Escena, reparto: &Reparto, tiempo: f32) {
    let camara = camara_en(tiempo);
    escena.agregar_resplandores(sombras_de_contacto(tiempo).into_iter());
    poner_decorado(escena, reparto);
    reparto.taller.poner(escena, &reparto.modelos, tiempo);
    escena.agregar_resplandor(luz_del_farol(parpadeo_del_farol(tiempo)));
    escena.agregar(
        reparto.modelos.nave,
        Mat4::from_translation(lugar_de_cobre(tiempo))
            * Mat4::from_rotation_y(giro_de_cobre(tiempo))
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_COBRE)),
    );
    if let Some(forma) = forma_de_ro(tiempo) {
        escena.agregar_animado(reparto.modelos.ro, forma, actuacion_de_ro(tiempo));
    }
    escena.agregar(reparto.modelos.brujula, forma_de_brujula(tiempo, &camara));
    escena.agregar_resplandores(ojo_de_brujula(tiempo, &camara).into_iter());
    if tiempo >= INICIO_DEL_AVISO {
        poner_invasion(escena, reparto, tiempo);
    }
    poner_despegue(escena, tiempo);
    escena.agregar_resplandores(polvo_dorado(tiempo).into_iter());
    escena.camara = camara;
}

fn parpadeo_del_farol(tiempo: f32) -> f32 {
    if !(INICIO_DE_LA_SOMBRA..FIN_DEL_PARPADEO).contains(&tiempo) {
        return 1.0;
    }
    let titileo = (tiempo * 37.0).sin() + (tiempo * 23.7 + 1.3).sin();
    if titileo > 0.9 { 0.15 } else { 1.0 }
}

fn poner_decorado(escena: &mut Escena, reparto: &Reparto) {
    let terraza = reparto.modelos.escenario.terraza_flotante;
    for (indice, (lugar, forma)) in TERRAZAS_LEJANAS.into_iter().enumerate() {
        let cima = lugar + Vec3::Y * forma.y * 0.5;
        let giro = indice as f32 * 1.3;
        let forma = forma_de_la_terraza(cima, forma.x, ESTIRAMIENTO_DE_LAS_TERRAZAS, giro);
        escena.agregar(terraza, forma);
    }
    escena.agregar_varios(reparto.modelos.silo, reparto.silos.transformaciones());
}

fn lugar_de_la_cosechadora(tiempo: f32) -> Vec3 {
    let subida = avance_entre(
        tiempo,
        INICIO_DE_LA_LLEGADA - 1.0,
        SALIDA_DEL_ENJAMBRE - 2.0,
    );
    LUGAR_DE_LA_COSECHADORA
        + Vec3::Y * (ALTURA_INICIAL_DE_LA_COSECHADORA + SUBIDA_DE_LA_COSECHADORA * subida)
}

fn poner_invasion(escena: &mut Escena, reparto: &Reparto, tiempo: f32) {
    let lugar = lugar_de_la_cosechadora(tiempo);
    reparto.modelos.poner_la_cosechadora(
        escena,
        Mat4::from_translation(lugar) * Mat4::from_scale(Vec3::splat(TAMANIO_DE_LA_COSECHADORA)),
        ACERO_DE_LA_COSECHADORA,
    );
    let pulso = 0.85 + 0.15 * (tiempo * 1.7 * TAU).sin();
    escena.agregar_resplandores(OJOS_DE_LA_COSECHADORA.into_iter().map(|ojo| {
        Resplandor::redondo(
            lugar + ojo * TAMANIO_DE_LA_COSECHADORA,
            RADIO_DE_LOS_OJOS * pulso,
            HALO_DE_LOS_OJOS,
        )
        .con_nucleo(NUCLEO_DE_LOS_OJOS, 0.35)
    }));
    let desde_la_salida = tiempo - SALIDA_DEL_ENJAMBRE;
    if desde_la_salida <= 0.0 {
        return;
    }
    let mut azar = Azar::nuevo(808);
    let mut segadores = Vec::with_capacity(SEGADORES_DEL_ENJAMBRE);
    for _ in 0..SEGADORES_DEL_ENJAMBRE {
        let retraso = azar.entre(0.0, 6.0);
        let destino = Vec3::new(azar.entre(-90.0, 90.0), azar.entre(-10.0, 60.0), 60.0);
        let fase = azar.entre(0.0, TAU);
        let recorrido = (desde_la_salida - retraso) * VELOCIDAD_DEL_ENJAMBRE;
        if recorrido <= 0.0 {
            continue;
        }
        let rumbo = (destino - lugar).normalize_or(Vec3::Z);
        let vaiven = Vec3::X * (tiempo * 1.4 + fase).sin() * 4.0;
        let puesto = lugar + Vec3::Y * 20.0 + rumbo * recorrido + vaiven;
        segadores.push(
            Mat4::from_translation(puesto) * Mat4::from_scale(Vec3::splat(TAMANIO_DE_SEGADOR)),
        );
    }
    escena.agregar_varios(reparto.modelos.segador, segadores.into_iter());
}
