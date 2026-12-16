use glam::Vec3;

use crate::motor::{Ambiente, Cielo};

const DISTANCIA_DE_NIEBLA: f32 = 470.0;
const COLOR_DE_NIEBLA: Vec3 = Vec3::new(0.86, 0.33, 0.10);
const DIRECCION_DE_LUZ: Vec3 = Vec3::new(0.25, 0.55, -0.8);
const NIEBLA_DEL_INTERIOR: f32 = 235.0;
const NIEBLA_DE_LA_SALIDA: f32 = 420.0;
const BRASA_DEL_HORNO: Vec3 = Vec3::new(0.92, 0.28, 0.06);
const CIELO_DE_LA_SALIDA: Vec3 = Vec3::new(0.88, 0.78, 0.56);
const LUZ_DEL_INTERIOR: Vec3 = Vec3::new(0.0, 0.35, -0.9);
const ROSA_DEL_AMANECER: Vec3 = Vec3::new(0.90, 0.46, 0.42);
const LUZ_DEL_AMANECER: Vec3 = Vec3::new(0.3, 0.6, 0.35);
const LUZ_DEL_MAPA: Vec3 = Vec3::new(-0.6, 0.55, 0.6);
const NIEBLA_DEL_MAPA: f32 = 900.0;
const CABECEO_DEL_MAPA: f32 = 0.62;

pub fn ambiente_de_verdeluz() -> Ambiente {
    Ambiente {
        direccion_de_luz: DIRECCION_DE_LUZ,
        color_de_niebla: COLOR_DE_NIEBLA,
        distancia_de_niebla: DISTANCIA_DE_NIEBLA,
        ..Ambiente::default()
    }
}

pub fn ambiente_de_los_arrozales() -> Ambiente {
    Ambiente {
        direccion_de_luz: LUZ_DEL_AMANECER,
        color_de_niebla: ROSA_DEL_AMANECER,
        distancia_de_niebla: DISTANCIA_DE_NIEBLA,
        ..Ambiente::default()
    }
}

pub fn ambiente_del_mapa() -> Ambiente {
    Ambiente {
        direccion_de_luz: LUZ_DEL_MAPA,
        distancia_de_niebla: NIEBLA_DEL_MAPA,
        cielo: Cielo {
            cabeceo: CABECEO_DEL_MAPA,
            ..Cielo::default()
        },
        ..ambiente_de_verdeluz()
    }
}

pub fn ambiente_del_interior(apertura_de_salida: f32, alcance: f32) -> Ambiente {
    let apertura = apertura_de_salida.clamp(0.0, 1.0);
    let distancia = NIEBLA_DEL_INTERIOR + (NIEBLA_DE_LA_SALIDA - NIEBLA_DEL_INTERIOR) * apertura;
    Ambiente {
        direccion_de_luz: LUZ_DEL_INTERIOR,
        color_de_niebla: BRASA_DEL_HORNO.lerp(CIELO_DE_LA_SALIDA, apertura),
        distancia_de_niebla: distancia * alcance,
        interior: 1.0,
        ..Ambiente::default()
    }
}
