use glam::Mat4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    TerrazaFlotante,
    Espantapajaros,
    Fumigador,
}

pub const TODAS_LAS_PIEZAS: [Pieza; 3] = [
    Pieza::TerrazaFlotante,
    Pieza::Espantapajaros,
    Pieza::Fumigador,
];

pub type Piezas = Vec<(Pieza, Mat4)>;
