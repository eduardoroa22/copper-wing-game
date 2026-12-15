use glam::Vec2;

use super::Sector;
use crate::juego::amenazas::{Amenazas, Numero};
use crate::juego::coreografia::{
    Cruce, EN_FILA, EN_HELICE, EN_TIJERA, EN_V, Formacion, Lado, Maniobra,
};
use crate::juego::enjambre::Escuadra;
use crate::juego::sucesos::Suceso;

pub const ADELANTO_SIN_TUTORIAL: f32 = 35.0;

const fn desde_atras(lado: Lado, formacion: Formacion) -> Numero {
    Numero::Segadores(Escuadra {
        maniobra: Maniobra::DesdeAtras {
            lado,
            junto_a_la_pared: false,
        },
        formacion,
        armada: true,
    })
}

const fn junto_a_la_pared(lado: Lado) -> Numero {
    Numero::Segadores(Escuadra {
        maniobra: Maniobra::DesdeAtras {
            lado,
            junto_a_la_pared: true,
        },
        formacion: EN_FILA,
        armada: false,
    })
}

const fn cruce(desde: Vec2, hasta: Vec2, comba: Vec2, formacion: Formacion) -> Numero {
    Numero::Segadores(Escuadra {
        maniobra: Maniobra::Cruce(Cruce {
            desde,
            hasta,
            comba,
            duracion: 3.4,
        }),
        formacion,
        armada: false,
    })
}

const fn desgranadoras(lado: Lado, pareja: bool) -> Numero {
    Numero::Desgranadoras { lado, pareja }
}

pub const CAMPOS: [(f32, Numero); 9] = [
    (44.0, desde_atras(Lado::Derecha, EN_V)),
    (
        52.0,
        cruce(
            Vec2::new(-75.0, 18.0),
            Vec2::new(75.0, -14.0),
            Vec2::ZERO,
            EN_FILA,
        ),
    ),
    (60.0, desgranadoras(Lado::Izquierda, true)),
    (65.0, desde_atras(Lado::Abajo, EN_HELICE)),
    (70.0, Numero::Tolva { sueltas: 2 }),
    (78.0, Numero::Empacadora(Lado::Abajo)),
    (82.0, desgranadoras(Lado::Derecha, true)),
    (
        86.0,
        cruce(
            Vec2::new(75.0, 30.0),
            Vec2::new(-75.0, 30.0),
            Vec2::new(0.0, -40.0),
            EN_TIJERA,
        ),
    ),
    (90.0, Numero::Empacadora(Lado::Abajo)),
];

pub const SILOS: [(f32, Numero); 4] = [
    (12.0, junto_a_la_pared(Lado::Izquierda)),
    (30.0, junto_a_la_pared(Lado::Derecha)),
    (45.0, desgranadoras(Lado::Izquierda, false)),
    (58.0, junto_a_la_pared(Lado::Izquierda)),
];

pub const COSECHADORA: [(f32, Numero); 2] = [
    (3.0, Numero::Tolva { sueltas: 0 }),
    (11.0, Numero::Tolva { sueltas: 0 }),
];

#[derive(Default)]
pub struct Programa {
    numeros: Vec<(f32, Numero)>,
    lanzados: usize,
}

impl Programa {
    pub fn para(sector: Sector, con_tutorial: bool) -> Self {
        let adelanto = if con_tutorial {
            0.0
        } else {
            ADELANTO_SIN_TUTORIAL
        };
        let numeros = match sector {
            Sector::Campos => CAMPOS
                .iter()
                .map(|(momento, numero)| (momento - adelanto, *numero))
                .collect(),
            Sector::Silos => SILOS.to_vec(),
            Sector::Cosechadora => COSECHADORA.to_vec(),
            Sector::Arena | Sector::Incursion | Sector::Final => Vec::new(),
        };
        Self {
            numeros,
            lanzados: 0,
        }
    }

    pub fn lanzar_pendientes(
        &mut self,
        tiempo: f32,
        amenazas: &mut Amenazas,
        objetivo: Vec2,
        sucesos: &mut Vec<Suceso>,
    ) {
        while let Some((momento, numero)) = self.numeros.get(self.lanzados) {
            if *momento > tiempo {
                break;
            }
            amenazas.lanzar(*numero, objetivo, sucesos);
            self.lanzados += 1;
        }
    }
}
