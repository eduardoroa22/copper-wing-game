use std::f32::consts::{PI, TAU};

use glam::{Mat4, Quat, Vec3};

use super::guion::{
    APRETONES_DEL_PERNO, CLIC_DE_LAS_GAFAS, CLIC_DEL_ENGANCHE, INICIO_DE_LA_LLEGADA,
    INICIO_DE_LA_SOMBRA, INICIO_DEL_DESPEGUE, MOMENTO_DEL_ARRANQUE,
};
use crate::utilidades::avance_entre;

pub const SUELO: f32 = -1.4;
pub const GIRO_DEL_TALLER: f32 = -0.4;
pub const TAMANIO_DE_COBRE: f32 = 4.8;
pub const TAMANIO_DE_RO: f32 = 1.65;
pub const TAMANIO_DE_BRUJULA: f32 = 0.6;
pub const TAMANIO_DE_BRUJULA_ENGANCHADA: f32 = 0.42;
pub const LUGAR_DE_COBRE_EN_TIERRA: Vec3 = Vec3::new(0.0, -0.18, 0.0);
pub const RO_EN_EL_TALLER: Vec3 = Vec3::new(1.35, SUELO, 1.75);
pub const ENGANCHE_DE_BRUJULA: Vec3 = Vec3::new(0.0, 0.62, 0.5);
pub const COSECHADORA_A_LO_LEJOS: Vec3 = Vec3::new(-10.0, 90.0, -450.0);
pub const FIN_DE_LA_ORBITA: f32 = INICIO_DE_LA_SOMBRA;
pub const RADIO_DE_LA_ORBITA: f32 = 0.9;
pub const ALTURA_DE_LA_ORBITA: f32 = 2.2;
const VUELTAS_POR_SEGUNDO: f32 = 1.1;
const VAIVEN_DE_LA_ORBITA: f32 = 0.12;
const RITMO_DEL_VAIVEN: f32 = 0.6;
const ACELERACION_DE_ARRANQUE: f32 = 70.0;
const SUBIDA_DEL_DESPEGUE: f32 = 0.12;
const DURACION_DEL_GIRO: f32 = 0.4;
const RESPIRACION: f32 = 0.012;
const RITMO_DE_RESPIRACION: f32 = 0.25;
const INCLINACION_DEL_APRETON: f32 = 3.0;
const DURACION_DEL_APRETON: f32 = 0.25;
const INCLINACION_DE_LAS_GAFAS: f32 = 4.0;
const DURACION_DE_LAS_GAFAS: f32 = 0.3;
const GIRO_HACIA_BRUJULA: f32 = 0.6;
const INICIO_DE_CUATRO: f32 = 19.4;

pub fn en_el_taller(local: Vec3) -> Vec3 {
    let plano = Quat::from_rotation_y(GIRO_DEL_TALLER) * Vec3::new(local.x, 0.0, local.z);
    LUGAR_DE_COBRE_EN_TIERRA * Vec3::new(1.0, 0.0, 1.0) + plano + Vec3::Y * local.y
}

pub fn giro_hacia(desde: Vec3, hacia: Vec3) -> f32 {
    let rumbo = hacia - desde;
    rumbo.x.atan2(rumbo.z)
}

fn giro_interpolado(desde: f32, hasta: f32, avance: f32) -> f32 {
    let diferencia = (hasta - desde + PI).rem_euclid(TAU) - PI;
    desde + diferencia * avance
}

pub fn pies_de_ro() -> Vec3 {
    en_el_taller(RO_EN_EL_TALLER)
}

pub fn cabeza_de_ro() -> Vec3 {
    pies_de_ro() + Vec3::Y * TAMANIO_DE_RO * 0.9
}

fn giros_de_ro() -> [(f32, f32); 3] {
    let pies = pies_de_ro();
    let hacia_el_morro = GIRO_DEL_TALLER - PI * 0.5;
    [
        (0.0, hacia_el_morro),
        (INICIO_DE_CUATRO, hacia_el_morro + GIRO_HACIA_BRUJULA),
        (
            INICIO_DE_LA_SOMBRA,
            giro_hacia(pies, COSECHADORA_A_LO_LEJOS),
        ),
    ]
}

fn giro_de_ro(tiempo: f32) -> f32 {
    let giros = giros_de_ro();
    let actual = giros
        .iter()
        .rposition(|(desde, _)| tiempo >= *desde)
        .unwrap_or(0);
    if actual == 0 {
        return giros[0].1;
    }
    let (desde, hasta) = (giros[actual - 1].1, giros[actual].1);
    let inicio = giros[actual].0;
    giro_interpolado(
        desde,
        hasta,
        avance_entre(tiempo, inicio, inicio + DURACION_DEL_GIRO),
    )
}

fn pulso(tiempo: f32, momento: f32, duracion: f32) -> f32 {
    let avance = (tiempo - momento) / duracion;
    if (0.0..1.0).contains(&avance) {
        (avance * PI).sin()
    } else {
        0.0
    }
}

fn inclinacion_de_ro(tiempo: f32) -> f32 {
    let apretones = APRETONES_DEL_PERNO
        .iter()
        .map(|momento| pulso(tiempo, *momento, DURACION_DEL_APRETON))
        .fold(0.0, f32::max);
    let gafas = pulso(tiempo, CLIC_DE_LAS_GAFAS, DURACION_DE_LAS_GAFAS);
    (apretones * INCLINACION_DEL_APRETON + gafas * INCLINACION_DE_LAS_GAFAS).to_radians()
}

pub fn forma_de_ro(tiempo: f32) -> Option<Mat4> {
    if tiempo >= INICIO_DEL_DESPEGUE {
        return None;
    }
    let respiracion = 1.0 + RESPIRACION * (0.5 - 0.5 * (tiempo * RITMO_DE_RESPIRACION * TAU).cos());
    Some(
        Mat4::from_translation(pies_de_ro())
            * Mat4::from_rotation_y(giro_de_ro(tiempo))
            * Mat4::from_rotation_x(inclinacion_de_ro(tiempo))
            * Mat4::from_scale(Vec3::new(1.0, respiracion, 1.0))
            * Mat4::from_translation(Vec3::Y * TAMANIO_DE_RO * 0.5)
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_RO)),
    )
}

fn vibracion_de_cobre(tiempo: f32) -> f32 {
    if tiempo < INICIO_DEL_DESPEGUE {
        return 0.0;
    }
    let revoluciones = avance_entre(tiempo, INICIO_DEL_DESPEGUE + 5.0, MOMENTO_DEL_ARRANQUE);
    (0.01 + 0.04 * revoluciones) * (tiempo * 60.0).sin()
}

pub fn lugar_de_cobre(tiempo: f32) -> Vec3 {
    let desde_el_arranque = (tiempo - MOMENTO_DEL_ARRANQUE).max(0.0);
    let recorrido = 0.5 * ACELERACION_DE_ARRANQUE * desde_el_arranque * desde_el_arranque;
    LUGAR_DE_COBRE_EN_TIERRA
        + Vec3::new(
            0.0,
            recorrido * SUBIDA_DEL_DESPEGUE + vibracion_de_cobre(tiempo),
            -recorrido,
        )
}

pub fn giro_de_cobre(tiempo: f32) -> f32 {
    if tiempo < INICIO_DEL_DESPEGUE {
        GIRO_DEL_TALLER
    } else {
        PI
    }
}

pub fn de_cobre(tiempo: f32, local: Vec3) -> Vec3 {
    lugar_de_cobre(tiempo) + Quat::from_rotation_y(giro_de_cobre(tiempo)) * local
}

pub fn orbita_de_brujula(tiempo: f32) -> Vec3 {
    let vuelta = tiempo * VUELTAS_POR_SEGUNDO;
    let vaiven = (tiempo * RITMO_DEL_VAIVEN * TAU).sin() * VAIVEN_DE_LA_ORBITA;
    let centro = pies_de_ro() + Vec3::Y * (TAMANIO_DE_RO * 0.5 + ALTURA_DE_LA_ORBITA + vaiven);
    centro + Vec3::new(vuelta.cos(), 0.0, vuelta.sin()) * RADIO_DE_LA_ORBITA
}

pub fn lugar_de_brujula(tiempo: f32) -> Vec3 {
    let nervios = (tiempo * 2.5 * TAU).sin() * 0.06 + (tiempo * 7.3).sin() * 0.015;
    let calma = (tiempo * 0.8 * TAU).sin() * 0.08;
    let enganche = de_cobre(tiempo, ENGANCHE_DE_BRUJULA);
    if tiempo < FIN_DE_LA_ORBITA {
        orbita_de_brujula(tiempo)
    } else if tiempo < INICIO_DE_LA_LLEGADA {
        pies_de_ro() + Vec3::new(0.35, 2.0 + nervios, -0.9)
    } else if tiempo < INICIO_DEL_DESPEGUE {
        pies_de_ro() + Vec3::new(-0.75, 2.25 + calma, 0.25)
    } else if tiempo < CLIC_DEL_ENGANCHE {
        let bajada = avance_entre(tiempo, INICIO_DEL_DESPEGUE, CLIC_DEL_ENGANCHE);
        enganche + Vec3::new(0.6, 1.3, 0.8) * (1.0 - bajada)
    } else {
        enganche
    }
}

pub fn tamanio_de_brujula(tiempo: f32) -> f32 {
    if tiempo < INICIO_DEL_DESPEGUE {
        TAMANIO_DE_BRUJULA
    } else {
        TAMANIO_DE_BRUJULA_ENGANCHADA
    }
}

#[cfg(test)]
mod pruebas {
    use super::{TAMANIO_DE_COBRE, TAMANIO_DE_RO, forma_de_ro, giro_interpolado, pies_de_ro};
    use glam::Vec3;

    #[test]
    fn cobre_mide_alrededor_de_vez_y_media_ro() {
        let alto_de_cobre = TAMANIO_DE_COBRE * 0.509;
        let proporcion = alto_de_cobre / TAMANIO_DE_RO;
        assert!((1.4..1.6).contains(&proporcion));
    }

    #[test]
    fn ro_tiene_los_pies_en_el_suelo() {
        let forma = forma_de_ro(5.0).unwrap_or_default();
        let pies = forma.transform_point3(Vec3::new(0.0, -0.5, 0.0));
        assert!((pies.y - pies_de_ro().y).abs() < 0.01);
    }

    #[test]
    fn el_giro_toma_el_camino_corto() {
        let medio = giro_interpolado(3.0, -3.0, 0.5);
        assert!(medio.abs() > 3.0);
    }
}
