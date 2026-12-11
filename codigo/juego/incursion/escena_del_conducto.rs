use std::f32::consts::PI;

use glam::{Mat3, Mat4, Quat, Vec3};

use super::escena::pulso_de_emergencia;
use super::mallas_del_conducto::LAMPARAS_DEL_PANEL;
use super::modelos_del_interior::{Lienzo, Parte};
use crate::juego::tunel::Tunel;
use crate::motor::{Resalte, Resplandor};

const LADOS: usize = 8;
const ROJO_DE_EMERGENCIA: [f32; 3] = [1.0, 0.1, 0.05];
const BORDE_EN_REPOSO: f32 = 0.015;
const BORDE_DEL_PULSO: f32 = 0.06;
const BRILLO_MINIMO: f32 = 0.25;
const FONDO_DE_LOS_BRILLOS: f32 = -150.0;
const FRENTE_DE_LOS_BRILLOS: f32 = 8.0;
const RADIO_DEL_BRILLO: f32 = 1.7;
const COLOR_DEL_BRILLO: [f32; 4] = [1.5, 0.1, 0.04, 0.32];
const NUCLEO_DEL_BRILLO: [f32; 3] = [1.0, 0.55, 0.4];
const ANILLOS_ENTRE_MAQUINAS: usize = 3;
const ALZADO_DE_LA_MAQUINA: f32 = 0.5;
const ANILLOS_POR_TRAMO: usize = 3;

pub fn componer_las_paredes(tunel: &Tunel, tiempo: f32, lienzo: &mut impl Lienzo) {
    let encendido = BRILLO_MINIMO + (1.0 - BRILLO_MINIMO) * pulso_de_emergencia(tiempo);
    let resalte = Resalte::de_borde(
        ROJO_DE_EMERGENCIA,
        BORDE_EN_REPOSO + BORDE_DEL_PULSO * encendido,
    );
    for (indice, forma) in tunel.paneles(true).enumerate() {
        let lado = indice % LADOS;
        let anillo = indice / LADOS;
        let parte = match lado {
            0 | 3 | 4 | 7 if (anillo / ANILLOS_POR_TRAMO).is_multiple_of(2) => {
                Parte::PanelConFranja
            }
            1 | 2 => Parte::PanelConTuberia,
            _ => Parte::PanelLiso,
        };
        lienzo.poner(parte, orientar(forma, lado), resalte);
        if anillo.is_multiple_of(ANILLOS_ENTRE_MAQUINAS) && (lado == 4 || lado == 7) {
            lienzo.poner(Parte::Maquinaria, sobre_la_pared(forma), resalte);
        }
    }
    for (indice, forma) in tunel.paneles(false).enumerate() {
        let lado = indice % LADOS;
        let parte = match lado {
            0 | 3 | 4 | 7 => Parte::PanelConLamparas,
            1 | 2 => Parte::PanelConTuberia,
            _ => Parte::PanelLiso,
        };
        let orientada = orientar(forma, lado);
        lienzo.poner(parte, orientada, resalte);
        if parte != Parte::PanelConLamparas {
            continue;
        }
        for lampara in LAMPARAS_DEL_PANEL {
            let lugar = orientada.transform_point3(lampara);
            if lugar.z > FONDO_DE_LOS_BRILLOS && lugar.z < FRENTE_DE_LOS_BRILLOS {
                lienzo.brillar(
                    Resplandor::redondo(lugar, RADIO_DEL_BRILLO, COLOR_DEL_BRILLO)
                        .con_nucleo(NUCLEO_DEL_BRILLO, 0.3)
                        .atenuado(encendido),
                );
            }
        }
    }
}

fn orientar(forma: Mat4, lado: usize) -> Mat4 {
    if lado == 3 || lado == 7 {
        forma * Mat4::from_rotation_y(PI)
    } else {
        forma
    }
}

fn sobre_la_pared(forma: Mat4) -> Mat4 {
    let a_lo_largo = forma.x_axis.truncate().normalize_or(Vec3::X);
    let hacia_dentro = forma.y_axis.truncate();
    let grosor = hacia_dentro.length();
    let hacia_dentro = hacia_dentro.normalize_or(Vec3::Y);
    let giro = Quat::from_mat3(&Mat3::from_cols(a_lo_largo, hacia_dentro, Vec3::Z));
    let lugar = forma.w_axis.truncate() + hacia_dentro * grosor * ALZADO_DE_LA_MAQUINA;
    Mat4::from_rotation_translation(giro, lugar)
}
