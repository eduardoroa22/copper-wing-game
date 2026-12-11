use glam::Vec3;

use crate::motor::Ambiente;

const DISTANCIA_DE_NIEBLA: f32 = 470.0;
const COLOR_DE_NIEBLA: Vec3 = Vec3::new(0.86, 0.33, 0.10);
const DIRECCION_DE_LUZ: Vec3 = Vec3::new(0.25, 0.55, -0.8);

pub fn ambiente_de_verdeluz() -> Ambiente {
    Ambiente {
        direccion_de_luz: DIRECCION_DE_LUZ,
        color_de_niebla: COLOR_DE_NIEBLA,
        distancia_de_niebla: DISTANCIA_DE_NIEBLA,
        ..Ambiente::default()
    }
}
