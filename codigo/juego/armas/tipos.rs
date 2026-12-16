use crate::juego::canion::Cadencia;
use crate::juego::explosiones::Estallido;
use crate::juego::sucesos::Suceso;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pieza {
    Ametralladora,
    Remachador,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TipoDeCanion {
    #[default]
    Laser,
    LaserGemelo,
    LaserTriple,
    Ametralladora,
    DobleAmetralladora,
    Remachador,
    Rayo,
}

pub struct Municion {
    pub rapidez: f32,
    pub vida: f32,
    pub largo: f32,
    pub halo: [f32; 4],
    pub nucleo: [f32; 3],
    pub radio: f32,
}

impl TipoDeCanion {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Laser => "LÁSER",
            Self::LaserGemelo => "LÁSER GEMELO",
            Self::LaserTriple => "LÁSER TRIPLE",
            Self::Ametralladora => "AMETRALLADORA",
            Self::DobleAmetralladora => "DOBLE AMETRALLADORA",
            Self::Remachador => "CAÑÓN REMACHADOR",
            Self::Rayo => "RAYO DE RIEGO",
        }
    }

    pub fn cadencia(self) -> Cadencia {
        let (por_segundo, calor) = match self {
            Self::Laser => return Cadencia::default(),
            Self::LaserGemelo => (7.0, 0.09),
            Self::LaserTriple => (6.0, 0.1),
            Self::Ametralladora => (15.0, 0.04),
            Self::DobleAmetralladora => (7.5, 0.075),
            Self::Remachador => (2.8, 0.13),
            Self::Rayo => (10.0, 0.055),
        };
        Cadencia { por_segundo, calor }
    }

    pub fn dispara_con_todo(self) -> bool {
        matches!(
            self,
            Self::LaserGemelo | Self::LaserTriple | Self::DobleAmetralladora
        )
    }

    pub fn es_continuo(self) -> bool {
        matches!(
            self,
            Self::Ametralladora | Self::DobleAmetralladora | Self::Rayo
        )
    }

    pub fn revienta(self) -> bool {
        self == Self::Remachador
    }

    pub fn suceso(self) -> Suceso {
        match self {
            Self::Laser | Self::LaserGemelo | Self::LaserTriple => Suceso::Disparo,
            Self::Ametralladora | Self::DobleAmetralladora => Suceso::DisparoDeBala,
            Self::Remachador => Suceso::DisparoDeRemache,
            Self::Rayo => Suceso::PulsoDelRayo,
        }
    }

    pub fn municion(self) -> Municion {
        match self {
            Self::Laser | Self::LaserGemelo | Self::Rayo => Municion {
                rapidez: 240.0,
                vida: 1.7,
                largo: 8.0,
                halo: [0.08, 1.0, 0.86, 0.85],
                nucleo: [0.92, 1.0, 0.98],
                radio: 1.0,
            },
            Self::LaserTriple => Municion {
                rapidez: 250.0,
                vida: 1.7,
                largo: 9.0,
                halo: [1.15, 0.62, 0.1, 0.8],
                nucleo: [1.0, 0.97, 0.8],
                radio: 1.05,
            },
            Self::Ametralladora | Self::DobleAmetralladora => Municion {
                rapidez: 330.0,
                vida: 0.95,
                largo: 4.2,
                halo: [1.3, 0.72, 0.16, 0.5],
                nucleo: [1.0, 0.94, 0.7],
                radio: 0.5,
            },
            Self::Remachador => Municion {
                rapidez: 185.0,
                vida: 1.9,
                largo: 3.4,
                halo: [1.0, 0.36, 0.08, 0.6],
                nucleo: [1.0, 0.8, 0.5],
                radio: 1.15,
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TipoDeMisil {
    Buscador,
    Enjambre,
    Trueno,
    Racimo,
    Semilla,
}

pub struct Vuelo {
    pub rapidez: f32,
    pub aceleracion: f32,
    pub giro: f32,
    pub vida: f32,
    pub espoleta: f32,
    pub vaiven: f32,
    pub tamanio: f32,
    pub llama: f32,
}

pub struct Ojiva {
    pub radio: f32,
    pub golpes: u32,
    pub estallido: Estallido,
    pub suceso: Suceso,
}

impl TipoDeMisil {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Buscador => "BUSCADOR DE CALOR",
            Self::Enjambre => "ENJAMBRE",
            Self::Trueno => "TRUENO",
            Self::Racimo | Self::Semilla => "RACIMO",
        }
    }

    pub fn montado(self) -> f32 {
        match self {
            Self::Buscador => 0.2,
            Self::Enjambre | Self::Semilla => 0.1,
            Self::Trueno => 0.23,
            Self::Racimo => 0.2,
        }
    }

    pub fn vuelo(self) -> Vuelo {
        let (rapidez, aceleracion, giro, vida, espoleta, vaiven, tamanio, llama) = match self {
            Self::Buscador => (190.0, 260.0, 4.6, 2.8, 2.2, 0.0, 1.7, 0.75),
            Self::Enjambre => (150.0, 210.0, 5.4, 2.8, 1.6, 9.0, 1.05, 0.5),
            Self::Trueno => (115.0, 90.0, 2.6, 4.0, 3.4, 0.0, 2.7, 1.3),
            Self::Racimo => (140.0, 160.0, 3.4, 1.5, 3.0, 0.0, 2.0, 0.85),
            Self::Semilla => (120.0, 260.0, 6.0, 1.5, 1.8, 5.0, 0.75, 0.42),
        };
        Vuelo {
            rapidez,
            aceleracion,
            giro,
            vida,
            espoleta,
            vaiven,
            tamanio,
            llama,
        }
    }

    pub fn ojiva(self) -> Ojiva {
        let (radio, golpes, estallido, suceso) = match self {
            Self::Buscador => (6.0, 4, Estallido::Misil, Suceso::MisilEstalla),
            Self::Enjambre => (4.0, 2, Estallido::Chasquido, Suceso::ChasquidoEstalla),
            Self::Trueno => (17.0, 12, Estallido::Trueno, Suceso::TruenoEstalla),
            Self::Racimo => (4.0, 2, Estallido::Semillero, Suceso::ChasquidoEstalla),
            Self::Semilla => (5.0, 2, Estallido::Semillero, Suceso::ChasquidoEstalla),
        };
        Ojiva {
            radio,
            golpes,
            estallido,
            suceso,
        }
    }
}
