use crate::juego::sucesos::Suceso;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estallido {
    Bala,
    Remache,
    Agua,
    Chasquido,
    Semillero,
    Misil,
    Trueno,
    DerriboChico,
    DerriboMediano,
    DerriboGrande,
    Colosal,
}

pub struct Receta {
    pub radio: f32,
    pub fuerza: f32,
    pub duracion: f32,
    pub fuego: usize,
    pub humo: usize,
    pub brasas: usize,
    pub metralla: usize,
    pub gotas: usize,
    pub ondas: usize,
    pub brillo: f32,
    pub tinte: [f32; 3],
}

const NARANJA: [f32; 3] = [1.0, 0.55, 0.18];
const DORADO: [f32; 3] = [1.0, 0.78, 0.25];
const TEAL: [f32; 3] = [0.3, 1.0, 0.95];
const BRASA_CLARA: [f32; 3] = [1.0, 0.66, 0.3];

const NADA: Receta = Receta {
    radio: 1.0,
    fuerza: 10.0,
    duracion: 1.0,
    fuego: 0,
    humo: 0,
    brasas: 0,
    metralla: 0,
    gotas: 0,
    ondas: 0,
    brillo: 1.0,
    tinte: NARANJA,
};

impl Estallido {
    pub fn de(suceso: Suceso) -> Option<Self> {
        match suceso {
            Suceso::SegadorDerribado
            | Suceso::EspantapajarosDerribado
            | Suceso::DesgranadoraDerribada => Some(Self::DerriboChico),
            Suceso::FumigadorDerribado
            | Suceso::FumigadorDerribadoATiempo
            | Suceso::EmpacadoraDerribada
            | Suceso::EscotillaRota
            | Suceso::EscudoRoto
            | Suceso::MinaEstalla
            | Suceso::AchicadoraRota
            | Suceso::SiloRoto => Some(Self::DerriboMediano),
            Suceso::TolvaDerribada
            | Suceso::TrasplantadoraDerribada
            | Suceso::PuntoDebilRoto
            | Suceso::MangueraRota
            | Suceso::RodillaRota
            | Suceso::VisorRoto
            | Suceso::TamborAlDescubierto => Some(Self::DerriboGrande),
            Suceso::JefeDerribado | Suceso::CosechadoraVencida | Suceso::DepositoRevienta => {
                Some(Self::Colosal)
            }
            _ => None,
        }
    }

    pub fn receta(self) -> Receta {
        match self {
            Self::Bala => Receta {
                radio: 0.9,
                fuerza: 14.0,
                duracion: 0.4,
                fuego: 1,
                brasas: 3,
                tinte: DORADO,
                ..NADA
            },
            Self::Remache => Receta {
                radio: 4.2,
                fuerza: 24.0,
                duracion: 0.8,
                fuego: 4,
                humo: 3,
                brasas: 7,
                metralla: 5,
                ondas: 1,
                brillo: 0.4,
                ..NADA
            },
            Self::Agua => Receta {
                radio: 1.4,
                fuerza: 15.0,
                gotas: 5,
                tinte: TEAL,
                ..NADA
            },
            Self::Chasquido => Receta {
                radio: 3.4,
                fuerza: 20.0,
                duracion: 0.65,
                fuego: 5,
                humo: 2,
                brasas: 8,
                tinte: DORADO,
                ..NADA
            },
            Self::Semillero => Receta {
                radio: 4.4,
                fuerza: 26.0,
                duracion: 0.75,
                fuego: 4,
                humo: 2,
                brasas: 18,
                ondas: 1,
                tinte: DORADO,
                ..NADA
            },
            Self::Misil => Receta {
                radio: 6.5,
                fuerza: 32.0,
                fuego: 11,
                humo: 6,
                brasas: 18,
                metralla: 4,
                ondas: 1,
                ..NADA
            },
            Self::Trueno => Receta {
                radio: 16.0,
                fuerza: 58.0,
                duracion: 1.5,
                fuego: 24,
                humo: 16,
                brasas: 46,
                metralla: 16,
                ondas: 2,
                brillo: 0.3,
                tinte: BRASA_CLARA,
                ..NADA
            },
            Self::DerriboChico => Receta {
                radio: 5.0,
                fuerza: 28.0,
                duracion: 0.9,
                fuego: 8,
                humo: 4,
                brasas: 12,
                metralla: 5,
                ..NADA
            },
            Self::DerriboMediano => Receta {
                radio: 8.5,
                fuerza: 36.0,
                duracion: 1.1,
                fuego: 14,
                humo: 8,
                brasas: 22,
                metralla: 9,
                ondas: 1,
                brillo: 0.75,
                ..NADA
            },
            Self::DerriboGrande => Receta {
                radio: 20.0,
                fuerza: 60.0,
                duracion: 1.6,
                fuego: 26,
                humo: 18,
                brasas: 50,
                metralla: 18,
                ondas: 2,
                brillo: 0.4,
                ..NADA
            },
            Self::Colosal => Receta {
                radio: 34.0,
                fuerza: 85.0,
                duracion: 2.1,
                fuego: 34,
                humo: 24,
                brasas: 70,
                metralla: 22,
                ondas: 3,
                brillo: 0.32,
                ..NADA
            },
        }
    }
}
