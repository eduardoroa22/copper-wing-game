use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    Acero,
    Naranja,
    Madera,
    Toxico,
    Nube,
    Ojo,
    TerrazaDeTrigo,
    TerrazaDeHuerto,
    Espantapajaros,
    Fumigador,
}

pub const TODAS_LAS_PIEZAS: [Pieza; 10] = [
    Pieza::Acero,
    Pieza::Naranja,
    Pieza::Madera,
    Pieza::Toxico,
    Pieza::Nube,
    Pieza::Ojo,
    Pieza::TerrazaDeTrigo,
    Pieza::TerrazaDeHuerto,
    Pieza::Espantapajaros,
    Pieza::Fumigador,
];

pub type Piezas = Vec<(Pieza, Mat4)>;

pub fn caja(centro: Vec3, tamanio: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(tamanio, Quat::IDENTITY, centro)
}

pub fn caja_girada(centro: Vec3, tamanio: Vec3, giro: Quat) -> Mat4 {
    Mat4::from_scale_rotation_translation(tamanio, giro, centro)
}
