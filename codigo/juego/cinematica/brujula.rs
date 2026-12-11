use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::camaras::{Plano, plano_en};
use super::guion::{INICIO_DE_LA_LLEGADA, INICIO_DEL_DESPEGUE, Voz, linea_en};
use super::puestos::{
    COSECHADORA_A_LO_LEJOS, FIN_DE_LA_ORBITA, SUELO, TAMANIO_DE_BRUJULA, cabeza_de_ro, giro_hacia,
    lugar_de_brujula, tamanio_de_brujula,
};
use crate::motor::{Camara, Resplandor};

const OJO_EN_EL_MODELO: Vec3 = Vec3::new(0.0, -0.03, 0.29);
const ADELANTO_DEL_OJO: f32 = 0.05;
const RADIO_DEL_OJO: f32 = 0.10;
const AMBAR: [f32; 3] = [1.0, 0.66, 0.18];
const ROJO: [f32; 3] = [1.0, 0.15, 0.08];
const AZUL: [f32; 3] = [0.25, 0.60, 1.0];
const ALARMA: f32 = 26.5;
const PARPADEO: f32 = 0.08;
const PARPADEOS: f32 = 3.0;
const INICIO_DEL_OJO_AZUL: f32 = 56.8;
const FIN_DEL_OJO_AZUL: f32 = 60.6;
const LATIDO_AL_HABLAR: f32 = 0.15;
const RITMO_DEL_LATIDO: f32 = 3.0;
const VAIVEN_DEL_GIRO: f32 = 8.0;
const COLOR_DE_LA_SOMBRA: [f32; 3] = [0.06, 0.03, 0.02];

pub fn color_del_ojo(tiempo: f32) -> Option<[f32; 3]> {
    let desde_la_alarma = tiempo - ALARMA;
    if (0.0..PARPADEO * PARPADEOS * 2.0).contains(&desde_la_alarma) {
        let fase = (desde_la_alarma / PARPADEO) as u32;
        return (fase % 2 == 1).then_some(ROJO);
    }
    Some(if tiempo < ALARMA {
        AMBAR
    } else if tiempo < INICIO_DEL_OJO_AZUL {
        ROJO
    } else if tiempo < FIN_DEL_OJO_AZUL {
        AZUL
    } else {
        AMBAR
    })
}

fn mirada(tiempo: f32, camara: &Camara) -> Vec3 {
    let lugar = lugar_de_brujula(tiempo);
    if tiempo < FIN_DE_LA_ORBITA {
        cabeza_de_ro()
    } else if tiempo < INICIO_DE_LA_LLEGADA || plano_en(tiempo).0 == Plano::OjoDeBrujula {
        camara.posicion
    } else if tiempo < INICIO_DEL_DESPEGUE {
        COSECHADORA_A_LO_LEJOS
    } else {
        lugar - Vec3::Z
    }
}

fn giro_de_brujula(tiempo: f32, camara: &Camara) -> f32 {
    let vaiven = VAIVEN_DEL_GIRO.to_radians() * (tiempo * 0.9).sin();
    giro_hacia(lugar_de_brujula(tiempo), mirada(tiempo, camara)) + vaiven
}

pub fn forma_de_brujula(tiempo: f32, camara: &Camara) -> Mat4 {
    Mat4::from_scale_rotation_translation(
        Vec3::splat(tamanio_de_brujula(tiempo)),
        Quat::from_rotation_y(giro_de_brujula(tiempo, camara)),
        lugar_de_brujula(tiempo),
    )
}

fn latido(tiempo: f32) -> f32 {
    let habla = linea_en(tiempo).is_some_and(|linea| linea.voz == Voz::Brujula);
    if habla {
        1.0 + LATIDO_AL_HABLAR * (0.5 + 0.5 * (tiempo * RITMO_DEL_LATIDO * TAU).sin())
    } else {
        1.0
    }
}

pub fn ojo_de_brujula(tiempo: f32, camara: &Camara) -> Option<Resplandor> {
    let [rojo, verde, azul] = color_del_ojo(tiempo)?;
    let tamanio = tamanio_de_brujula(tiempo);
    let lugar = lugar_de_brujula(tiempo);
    let giro = Quat::from_rotation_y(giro_de_brujula(tiempo, camara));
    let hacia_camara = (camara.posicion - lugar).normalize_or(Vec3::Z);
    let ojo = lugar + giro * OJO_EN_EL_MODELO * tamanio + hacia_camara * ADELANTO_DEL_OJO;
    let radio = RADIO_DEL_OJO * tamanio / TAMANIO_DE_BRUJULA * latido(tiempo);
    let claro = [0.5 + rojo * 0.5, 0.5 + verde * 0.5, 0.5 + azul * 0.5];
    Some(Resplandor::redondo(ojo, radio, [rojo, verde, azul, 0.0]).con_nucleo(claro, 0.4))
}

pub fn sombra_de_brujula(tiempo: f32) -> Resplandor {
    let lugar = lugar_de_brujula(tiempo);
    let altura = (lugar.y - SUELO).max(0.0);
    let opacidad = 0.45 / (1.0 + 0.8 * altura);
    let radio = 0.35 * (1.0 + 0.25 * altura);
    let [rojo, verde, azul] = COLOR_DE_LA_SOMBRA;
    Resplandor::redondo(
        Vec3::new(lugar.x, SUELO + 0.03, lugar.z),
        radio,
        [rojo * opacidad, verde * opacidad, azul * opacidad, opacidad],
    )
    .en_el_suelo()
}

#[cfg(test)]
mod pruebas {
    use super::{AMBAR, AZUL, ROJO, color_del_ojo};
    use crate::juego::cinematica::puestos::{
        FIN_DE_LA_ORBITA, GIRO_DEL_TALLER, LUGAR_DE_COBRE_EN_TIERRA, TAMANIO_DE_COBRE,
        orbita_de_brujula,
    };
    use glam::{Quat, Vec3};

    const SILUETA_DE_COBRE: [(Vec3, Vec3); 4] = [
        (Vec3::new(-0.27, -0.25, -0.39), Vec3::new(0.27, 0.13, -0.08)),
        (Vec3::new(-0.5, -0.25, -0.08), Vec3::new(0.5, 0.25, 0.16)),
        (Vec3::new(-0.14, -0.25, 0.16), Vec3::new(0.14, 0.25, 0.24)),
        (Vec3::new(-0.14, -0.25, 0.24), Vec3::new(0.14, 0.02, 0.39)),
    ];

    fn distancia_a_cobre(punto: Vec3) -> f32 {
        let local = Quat::from_rotation_y(-GIRO_DEL_TALLER) * (punto - LUGAR_DE_COBRE_EN_TIERRA);
        SILUETA_DE_COBRE
            .iter()
            .map(|(minimo, maximo)| {
                let cercano = local.clamp(*minimo * TAMANIO_DE_COBRE, *maximo * TAMANIO_DE_COBRE);
                cercano.distance(local)
            })
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn la_orbita_de_brujula_no_toca_a_cobre() {
        let mut tiempo = 0.0;
        while tiempo < FIN_DE_LA_ORBITA {
            assert!(distancia_a_cobre(orbita_de_brujula(tiempo)) >= 0.4);
            tiempo += 0.05;
        }
    }

    #[test]
    fn el_ojo_pasa_de_ambar_a_rojo_parpadeando_y_se_pone_azul_al_pensar() {
        assert_eq!(color_del_ojo(10.0), Some(AMBAR));
        assert_eq!(color_del_ojo(26.52), None);
        assert_eq!(color_del_ojo(26.6), Some(ROJO));
        assert_eq!(color_del_ojo(40.0), Some(ROJO));
        assert_eq!(color_del_ojo(58.0), Some(AZUL));
        assert_eq!(color_del_ojo(62.0), Some(AMBAR));
    }
}
