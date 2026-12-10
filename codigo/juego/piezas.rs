use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    Nube,
    TerrazaFlotante,
    Espantapajaros,
    Fumigador,
}

pub const TODAS_LAS_PIEZAS: [Pieza; 4] = [
    Pieza::Nube,
    Pieza::TerrazaFlotante,
    Pieza::Espantapajaros,
    Pieza::Fumigador,
];

pub type Piezas = Vec<(Pieza, Mat4)>;

pub fn caja_girada(centro: Vec3, tamanio: Vec3, giro: Quat) -> Mat4 {
    Mat4::from_scale_rotation_translation(tamanio, giro, centro)
}
