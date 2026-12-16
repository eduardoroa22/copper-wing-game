use super::ficha::Ficha;
use super::fichas::{AVISPA, BUEY, COBRE, COBRE_DOBLE, COLIBRI, CONDOR, LIBELULA};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Aeronave {
    #[default]
    Cobre,
    Colibri,
    Avispa,
    CobreDoble,
    Buey,
    Libelula,
    Condor,
}

impl Aeronave {
    pub const TODAS: [Self; 7] = [
        Self::Cobre,
        Self::Colibri,
        Self::Avispa,
        Self::CobreDoble,
        Self::Buey,
        Self::Libelula,
        Self::Condor,
    ];

    pub fn desde_clave(clave: u32) -> Option<Self> {
        Self::TODAS.get(clave as usize).copied()
    }

    pub fn a_un_paso(self, paso: isize) -> Self {
        let cuantas = Self::TODAS.len() as isize;
        Self::TODAS[(self as isize + paso).rem_euclid(cuantas) as usize]
    }

    pub fn ficha(self) -> &'static Ficha {
        match self {
            Self::Cobre => &COBRE,
            Self::Colibri => &COLIBRI,
            Self::Avispa => &AVISPA,
            Self::CobreDoble => &COBRE_DOBLE,
            Self::Buey => &BUEY,
            Self::Libelula => &LIBELULA,
            Self::Condor => &CONDOR,
        }
    }
}
