use glam::{Quat, Vec3};

use super::brujula::sombra_de_brujula;
use super::farol::FAROL;
use super::guion::{INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA, INICIO_DEL_DESPEGUE};
use super::puestos::{
    LUGAR_DE_COBRE_EN_TIERRA, SUELO, de_cobre, giro_de_cobre, lugar_de_cobre, pies_de_ro,
};
use super::taller::{CAJAS, bidones};
use crate::motor::Resplandor;
use crate::utilidades::avance_entre;

const ALTURA_DE_LA_SOMBRA: f32 = SUELO + 0.03;
const COLOR_DE_LA_SOMBRA: [f32; 3] = [0.06, 0.03, 0.02];
const BANCO: (Vec3, f32) = (Vec3::new(-3.2, SUELO, 1.8), 0.9);
const TREN_DE_COBRE: [Vec3; 3] = [
    Vec3::new(0.0, 0.0, 1.3),
    Vec3::new(0.9, 0.0, -1.0),
    Vec3::new(-0.9, 0.0, -1.0),
];
const RADIO_DEL_CUERPO_DE_COBRE: f32 = 1.6;
const ESTIRAMIENTO_DEL_CUERPO_DE_COBRE: f32 = 0.5;
const ALTURA_A_LA_QUE_SE_PIERDE: f32 = 4.0;
const SOMBRA_GIGANTE: (f32, f32, f32) = (7.0, 5.0, 0.55);
const ENTRADA_DE_LA_SOMBRA_GIGANTE: f32 = -32.0;
const PARADA_DE_LA_SOMBRA_GIGANTE: f32 = 3.0;
const RAPIDEZ_DE_LA_SOMBRA_GIGANTE: f32 = 8.0;

fn sombra(centro: Vec3, eje: Vec3, radio: f32, opacidad: f32) -> Resplandor {
    let [rojo, verde, azul] = COLOR_DE_LA_SOMBRA;
    let suelo = Vec3::new(centro.x, ALTURA_DE_LA_SOMBRA, centro.z);
    Resplandor::redondo(
        suelo,
        radio,
        [rojo * opacidad, verde * opacidad, azul * opacidad, opacidad],
    )
    .alargado(eje)
    .en_el_suelo()
}

fn sombras_de_cobre(tiempo: f32, sombras: &mut Vec<Resplandor>) {
    let altura = lugar_de_cobre(tiempo).y - LUGAR_DE_COBRE_EN_TIERRA.y;
    let presencia = (1.0 - altura / ALTURA_A_LA_QUE_SE_PIERDE).clamp(0.0, 1.0);
    if presencia <= 0.0 {
        return;
    }
    let giro = Quat::from_rotation_y(giro_de_cobre(tiempo));
    sombras.push(sombra(
        lugar_de_cobre(tiempo),
        giro * Vec3::Z * ESTIRAMIENTO_DEL_CUERPO_DE_COBRE,
        RADIO_DEL_CUERPO_DE_COBRE,
        0.45 * presencia,
    ));
    for rueda in TREN_DE_COBRE {
        sombras.push(sombra(
            de_cobre(tiempo, rueda),
            Vec3::ZERO,
            0.35,
            0.6 * presencia,
        ));
    }
}

fn sombras_del_atrezo(sombras: &mut Vec<Resplandor>) {
    for (lugar, giro, tumbado) in bidones() {
        let eje = if tumbado {
            Quat::from_rotation_y(giro) * Vec3::X * 0.25
        } else {
            Vec3::ZERO
        };
        sombras.push(sombra(lugar, eje, 0.5, 0.5));
    }
    for (lugar, lado, _) in CAJAS.iter().filter(|(lugar, _, _)| lugar.y <= SUELO) {
        sombras.push(sombra(*lugar, Vec3::ZERO, 0.55 * lado + 0.1, 0.5));
    }
    sombras.push(sombra(BANCO.0, Vec3::X * BANCO.1, 0.55, 0.4));
    sombras.push(sombra(FAROL, Vec3::ZERO, 0.2, 0.5));
}

fn sombra_gigante(tiempo: f32) -> Option<Resplandor> {
    if !(INICIO_DE_LA_SOMBRA..INICIO_DE_LA_LLEGADA).contains(&tiempo) {
        return None;
    }
    let recorrido = (tiempo - INICIO_DE_LA_SOMBRA) * RAPIDEZ_DE_LA_SOMBRA_GIGANTE;
    let x = (ENTRADA_DE_LA_SOMBRA_GIGANTE + recorrido).min(PARADA_DE_LA_SOMBRA_GIGANTE);
    let (radio, estiramiento, opacidad) = SOMBRA_GIGANTE;
    let entrada = avance_entre(tiempo, INICIO_DE_LA_SOMBRA, INICIO_DE_LA_SOMBRA + 2.0);
    Some(sombra(
        Vec3::new(x, SUELO, 0.5),
        Vec3::X * estiramiento,
        radio,
        opacidad * entrada,
    ))
}

pub fn sombras_de_contacto(tiempo: f32) -> Vec<Resplandor> {
    let mut sombras = Vec::with_capacity(16);
    sombras.extend(sombra_gigante(tiempo));
    sombras_de_cobre(tiempo, &mut sombras);
    if tiempo < INICIO_DEL_DESPEGUE {
        sombras.push(sombra(pies_de_ro(), Vec3::ZERO, 0.42, 0.5));
    }
    sombras_del_atrezo(&mut sombras);
    sombras.push(sombra_de_brujula(tiempo));
    sombras
}
