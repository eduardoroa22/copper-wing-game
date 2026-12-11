use glam::Vec2;

use super::compuerta::Ranura;
use super::rodillo::Barrido;

pub const ENTRADA_DE_LAS_PIEZAS: f32 = -260.0;
pub const LIMITE_DE_LAS_PIEZAS: f32 = 30.0;

#[derive(Clone, Copy, Debug)]
pub enum Pieza {
    Compuerta {
        ranura: Ranura,
        hueco: f32,
        ancho: f32,
    },
    Rodillo {
        barrido: Barrido,
        centro: f32,
        amplitud: f32,
        periodo: f32,
    },
    Engranaje {
        angulo: f32,
        velocidad: f32,
    },
    Bidon(Vec2),
    Escoltas(Vec2),
}

const fn compuerta(ranura: Ranura, hueco: f32, ancho: f32) -> Pieza {
    Pieza::Compuerta {
        ranura,
        hueco,
        ancho,
    }
}

const fn rodillo(barrido: Barrido, amplitud: f32, periodo: f32) -> Pieza {
    Pieza::Rodillo {
        barrido,
        centro: 0.0,
        amplitud,
        periodo,
    }
}

pub const GUION_DEL_CONDUCTO: [(f32, Pieza); 14] = [
    (1.5, compuerta(Ranura::Vertical, 0.0, 10.0)),
    (4.3, compuerta(Ranura::Vertical, 12.0, 10.0)),
    (7.1, compuerta(Ranura::Vertical, -12.0, 10.0)),
    (8.4, Pieza::Bidon(Vec2::new(-11.0, -7.0))),
    (
        10.0,
        Pieza::Engranaje {
            angulo: 2.4,
            velocidad: 0.9,
        },
    ),
    (14.6, rodillo(Barrido::EnAltura, 11.0, 3.4)),
    (17.4, rodillo(Barrido::EnAnchura, 16.0, 3.8)),
    (18.8, Pieza::Bidon(Vec2::new(10.0, 7.0))),
    (20.2, compuerta(Ranura::Horizontal, 6.0, 8.0)),
    (21.8, compuerta(Ranura::Horizontal, -6.0, 8.0)),
    (23.2, Pieza::Escoltas(Vec2::new(0.0, 5.0))),
    (25.4, Pieza::Bidon(Vec2::new(0.0, -9.0))),
    (
        26.4,
        Pieza::Engranaje {
            angulo: 0.6,
            velocidad: -1.15,
        },
    ),
    (28.6, compuerta(Ranura::Vertical, 8.0, 11.0)),
];
