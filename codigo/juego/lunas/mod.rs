mod cuaderno;
mod depuracion;
mod esfera;
mod mapa;
mod modelos;
mod orbitas;
#[cfg(test)]
mod pruebas_del_mapa;
mod rotulos;
mod vista;

pub use self::cuaderno::Cuaderno;
pub use self::depuracion::{cuaderno_de_depuracion, inicio_en_el_mapa};
pub use self::mapa::{Destino, Mapa};
pub use self::modelos::ModelosDeLasLunas;

use super::nivel::{Aguamansa, Itinerario, Verdeluz};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Luna {
    Verdeluz,
    Vecina,
    Seca,
    Lejana,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Abierta,
    EnCamino,
    SinSenial,
}

impl Luna {
    pub const TODAS: [Self; 4] = [Self::Verdeluz, Self::Vecina, Self::Seca, Self::Lejana];

    pub fn itinerario(self) -> Option<&'static dyn Itinerario> {
        match self {
            Self::Verdeluz => Some(&Verdeluz),
            Self::Vecina => Some(&Aguamansa),
            Self::Seca | Self::Lejana => None,
        }
    }

    pub fn de(itinerario: &dyn Itinerario) -> Self {
        let mismo_comienzo = |luna: &Self| {
            luna.itinerario()
                .is_some_and(|otro| otro.primer_sector() == itinerario.primer_sector())
        };
        Self::TODAS
            .into_iter()
            .find(mismo_comienzo)
            .unwrap_or(Self::Verdeluz)
    }

    pub fn tiene_historia(self) -> bool {
        self == Self::Verdeluz
    }

    pub fn previa(self) -> Option<Self> {
        match self {
            Self::Verdeluz => None,
            Self::Vecina => Some(Self::Verdeluz),
            Self::Seca => Some(Self::Vecina),
            Self::Lejana => Some(Self::Seca),
        }
    }

    pub fn siguiente(self) -> Option<Self> {
        Self::TODAS
            .into_iter()
            .find(|luna| luna.previa() == Some(self))
    }

    fn vecina_en_el_mapa(self, paso: isize) -> Self {
        let ultima = Self::TODAS.len() - 1;
        Self::TODAS[self.puesto().saturating_add_signed(paso).min(ultima)]
    }

    fn puesto(self) -> usize {
        self as usize
    }

    fn archivo_del_puntaje(self) -> &'static str {
        match self {
            Self::Verdeluz => "mejor_puntaje.txt",
            Self::Vecina => "mejor_puntaje_luna_2.txt",
            Self::Seca => "mejor_puntaje_luna_3.txt",
            Self::Lejana => "mejor_puntaje_luna_4.txt",
        }
    }

    fn archivo_de_la_medalla(self) -> &'static str {
        match self {
            Self::Verdeluz => "mejor_medalla.txt",
            Self::Vecina => "mejor_medalla_luna_2.txt",
            Self::Seca => "mejor_medalla_luna_3.txt",
            Self::Lejana => "mejor_medalla_luna_4.txt",
        }
    }
}
