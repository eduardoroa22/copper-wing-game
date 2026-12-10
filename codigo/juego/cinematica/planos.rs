use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec2, Vec3};

use super::Reparto;
use super::guion::{
    INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA, INICIO_DEL_AVISO, INICIO_DEL_DESPEGUE,
    INICIO_DEL_TALLER, MOMENTO_DEL_ARRANQUE, SALIDA_DEL_ENJAMBRE,
};
use crate::juego::escenario::MEDIDAS_DE_LA_TERRAZA;
use crate::motor::{Camara, Escena};
use crate::utilidades::{Azar, avance_entre};

const TERRAZA_DE_CASA: (Vec3, Vec3) = (Vec3::new(0.0, -1.75, 0.5), Vec3::new(17.0, 0.7, 13.0));
const TERRAZAS_LEJANAS: [(Vec3, Vec3); 6] = [
    (Vec3::new(-34.0, -9.0, -46.0), Vec3::new(26.0, 1.0, 18.0)),
    (Vec3::new(30.0, 4.0, -70.0), Vec3::new(30.0, 1.0, 20.0)),
    (Vec3::new(-12.0, 12.0, -112.0), Vec3::new(34.0, 1.2, 22.0)),
    (Vec3::new(52.0, -14.0, -128.0), Vec3::new(30.0, 1.2, 22.0)),
    (Vec3::new(-60.0, 2.0, -150.0), Vec3::new(36.0, 1.2, 24.0)),
    (Vec3::new(8.0, -20.0, -180.0), Vec3::new(40.0, 1.4, 26.0)),
];
const TAMANIO_DE_COBRE: f32 = 2.8;
const TAMANIO_DE_RO: f32 = 1.6;
const LUGAR_DE_COBRE_EN_TIERRA: Vec3 = Vec3::new(0.0, -0.7, 0.0);
const GIRO_DE_COBRE_EN_TIERRA: f32 = -0.4;
const TAMANIO_DE_BRUJULA: f32 = 0.75;
const LUGAR_DE_RO: Vec3 = Vec3::new(2.6, -0.6, 1.4);
const GIRO_DE_RO: f32 = -0.5;
const ENGANCHE_DE_BRUJULA: Vec3 = Vec3::new(0.0, 0.62, 0.75);
const ACELERACION_DE_ARRANQUE: f32 = 70.0;
const SEGADORES_DEL_ENJAMBRE: usize = 60;
const VELOCIDAD_DEL_ENJAMBRE: f32 = 55.0;
const TAMANIO_DE_SEGADOR: f32 = 4.0;
const TAMANIO_DE_LA_COSECHADORA: f32 = 320.0;
const HUMOS_DEL_ARRANQUE: usize = 26;

pub fn componer_plano(escena: &mut Escena, reparto: &Reparto, tiempo: f32) {
    poner_decorado(escena, reparto);
    if tiempo < INICIO_DEL_TALLER {
        escena.camara = camara_del_amanecer(tiempo);
        poner_taller(escena, reparto, tiempo);
    } else if tiempo < INICIO_DEL_AVISO {
        escena.camara = camara_del_taller(tiempo);
        poner_taller(escena, reparto, tiempo);
    } else if tiempo < INICIO_DEL_DESPEGUE {
        escena.camara = camara_de_la_llegada(tiempo);
        poner_taller(escena, reparto, tiempo);
        poner_invasion(escena, reparto, tiempo);
    } else {
        escena.camara = camara_del_despegue(tiempo);
        poner_despegue(escena, reparto, tiempo);
        poner_invasion(escena, reparto, tiempo);
    }
}

fn caja(lugar: Vec3, forma: Vec3) -> Mat4 {
    Mat4::from_translation(lugar) * Mat4::from_scale(forma)
}

fn figura(lugar: Vec3, giro: f32, tamanio: f32) -> Mat4 {
    Mat4::from_translation(lugar)
        * Mat4::from_rotation_y(giro)
        * Mat4::from_scale(Vec3::splat(tamanio))
}

fn poner_decorado(escena: &mut Escena, reparto: &Reparto) {
    escena.agregar(reparto.terraza, caja(TERRAZA_DE_CASA.0, TERRAZA_DE_CASA.1));
    let escenario = reparto.modelos.escenario;
    for (indice, (lugar, forma)) in TERRAZAS_LEJANAS.into_iter().enumerate() {
        let modelo = if indice % 2 == 0 {
            escenario.terraza_de_trigo
        } else {
            escenario.terraza_de_huerto
        };
        let escala = Vec2::new(forma.x, forma.z) / MEDIDAS_DE_LA_TERRAZA;
        let alto = (escala.x + escala.y) * 0.5;
        let cima = lugar + Vec3::Y * forma.y * 0.5;
        let giro = indice as f32 * 1.3;
        escena.agregar(
            modelo,
            Mat4::from_scale_rotation_translation(
                Vec3::new(escala.x, alto, escala.y),
                Quat::from_rotation_y(giro),
                cima,
            ),
        );
    }
    escena.agregar_varios(reparto.modelos.silo, reparto.silos.transformaciones());
}

fn poner_taller(escena: &mut Escena, reparto: &Reparto, tiempo: f32) {
    let vuelta = tiempo * 1.1;
    let ronda = Vec3::new(
        vuelta.cos() * 1.9,
        2.1 + (tiempo * 2.3).sin() * 0.15,
        vuelta.sin() * 1.9,
    );
    escena.agregar(
        reparto.modelos.nave,
        figura(
            LUGAR_DE_COBRE_EN_TIERRA,
            GIRO_DE_COBRE_EN_TIERRA,
            TAMANIO_DE_COBRE,
        ),
    );
    escena.agregar(reparto.ro, figura(LUGAR_DE_RO, GIRO_DE_RO, TAMANIO_DE_RO));
    escena.agregar(reparto.brujula, figura(ronda, -vuelta, TAMANIO_DE_BRUJULA));
}

fn poner_despegue(escena: &mut Escena, reparto: &Reparto, tiempo: f32) {
    let lugar = lugar_de_cobre_al_despegar(tiempo);
    let temblor = avance_entre(tiempo, INICIO_DEL_DESPEGUE + 6.0, MOMENTO_DEL_ARRANQUE);
    let vibracion = Vec3::Y * (tiempo * 60.0).sin() * 0.03 * temblor;
    escena.agregar(
        reparto.modelos.nave,
        figura(lugar + vibracion, PI, TAMANIO_DE_COBRE),
    );
    escena.agregar(
        reparto.brujula,
        figura(
            lugar + vibracion + ENGANCHE_DE_BRUJULA,
            PI,
            TAMANIO_DE_BRUJULA * 0.7,
        ),
    );
    let desde_el_arranque = tiempo - MOMENTO_DEL_ARRANQUE;
    if desde_el_arranque > 0.0 && desde_el_arranque < 2.5 {
        poner_humo(escena, reparto, desde_el_arranque);
    }
}

fn poner_humo(escena: &mut Escena, reparto: &Reparto, desde_el_arranque: f32) {
    let mut azar = Azar::nuevo(55);
    for _ in 0..HUMOS_DEL_ARRANQUE {
        let rumbo = Vec3::new(
            azar.entre(-1.0, 1.0),
            azar.entre(-0.2, 1.0),
            azar.entre(0.2, 1.0),
        );
        let lugar = LUGAR_DE_COBRE_EN_TIERRA
            + Vec3::new(0.0, 0.2, 1.6)
            + rumbo * desde_el_arranque * azar.entre(1.0, 3.0);
        let tamanio = azar.entre(0.2, 0.5) * (1.0 - desde_el_arranque / 2.5);
        escena.agregar(
            reparto.modelos.chispa,
            figura(lugar, desde_el_arranque * 5.0, tamanio),
        );
    }
}

fn poner_invasion(escena: &mut Escena, reparto: &Reparto, tiempo: f32) {
    let subida = avance_entre(tiempo, INICIO_DE_LA_LLEGADA, SALIDA_DEL_ENJAMBRE + 2.0);
    let lugar = Vec3::new(30.0, -260.0 + 330.0 * subida, -520.0);
    escena.agregar(
        reparto.modelos.cosechadora,
        figura(lugar, 0.0, TAMANIO_DE_LA_COSECHADORA),
    );
    let desde_la_salida = tiempo - SALIDA_DEL_ENJAMBRE;
    if desde_la_salida <= 0.0 {
        return;
    }
    let mut azar = Azar::nuevo(808);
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
        escena.agregar(
            reparto.modelos.segador,
            figura(puesto, 0.0, TAMANIO_DE_SEGADOR),
        );
    }
}

fn lugar_de_cobre_al_despegar(tiempo: f32) -> Vec3 {
    let desde_el_arranque = (tiempo - MOMENTO_DEL_ARRANQUE).max(0.0);
    let recorrido = 0.5 * ACELERACION_DE_ARRANQUE * desde_el_arranque * desde_el_arranque;
    LUGAR_DE_COBRE_EN_TIERRA + Vec3::new(0.0, recorrido * 0.12, -recorrido)
}

fn camara(posicion: Vec3, objetivo: Vec3, grados: f32) -> Camara {
    Camara {
        posicion,
        objetivo,
        campo_visual: grados.to_radians(),
        plano_cercano: 0.2,
        plano_lejano: 1500.0,
    }
}

fn camara_del_amanecer(tiempo: f32) -> Camara {
    let paseo = avance_entre(tiempo, 0.0, INICIO_DEL_TALLER);
    let posicion = Vec3::new(
        -46.0 + 30.0 * paseo,
        16.0 - 6.0 * paseo,
        58.0 - 20.0 * paseo,
    );
    camara(posicion, Vec3::new(0.0, -2.0, -60.0), 55.0)
}

fn camara_del_taller(tiempo: f32) -> Camara {
    let angulo = 0.95 + (tiempo - INICIO_DEL_TALLER) * 0.035;
    let mirada = avance_entre(tiempo, INICIO_DE_LA_SOMBRA, INICIO_DE_LA_SOMBRA + 5.0);
    let posicion = Vec3::new(angulo.cos() * 8.5, 1.0, angulo.sin() * 8.5);
    camara(posicion, Vec3::new(0.8, 0.1 + 7.0 * mirada, 0.0), 50.0)
}

fn camara_de_la_llegada(tiempo: f32) -> Camara {
    let empuje = avance_entre(tiempo, INICIO_DE_LA_LLEGADA, INICIO_DEL_DESPEGUE);
    let posicion = Vec3::new(5.5 - empuje, 2.6, 11.0 - 2.0 * empuje);
    camara(posicion, Vec3::new(4.0, 9.0, -200.0), 58.0)
}

fn camara_del_despegue(tiempo: f32) -> Camara {
    let giro = avance_entre(tiempo, INICIO_DEL_DESPEGUE, MOMENTO_DEL_ARRANQUE);
    let seguimiento = avance_entre(tiempo, MOMENTO_DEL_ARRANQUE, MOMENTO_DEL_ARRANQUE + 1.5);
    let posicion = Vec3::new(5.0 - 2.0 * giro, 1.7 + 0.6 * giro, 6.5 + giro);
    let objetivo = Vec3::new(0.0, -0.2, 0.0).lerp(lugar_de_cobre_al_despegar(tiempo), seguimiento);
    camara(posicion, objetivo, 52.0 + 10.0 * seguimiento)
}
