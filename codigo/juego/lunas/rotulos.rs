use super::cuaderno::Marca;
use super::{Estado, Luna};

pub const TITULO: &str = "MAPA DE LUNAS";
pub const AYUDA: &str = "A / D: ELEGIR · ESC: TÍTULO";
const ORDEN_DE_VOLAR: &str = "ENTER: VOLAR";
const ORDEN_CON_HISTORIA: &str = "ENTER: VOLAR · C: VER LA HISTORIA";
const SIN_SENIAL: &str = "SIN SEÑAL";
const SENIAL_RECIBIDA: &str = "SEÑAL RECIBIDA";
const RUTA_EN_PREPARACION: &str = "RUTA EN PREPARACIÓN";
const SIN_NOMBRE: &str = "LUNA SIN NOMBRE";
const SIN_MEDALLA: &str = "SIN MEDALLA TODAVÍA";
const NADIE_RESPONDE: &str = "NADIE RESPONDE";

impl Luna {
    pub fn nombre(self) -> &'static str {
        match self {
            Self::Verdeluz => "VERDELUZ",
            Self::Vecina => "AGUAMANSA",
            Self::Seca | Self::Lejana => SIN_NOMBRE,
        }
    }
}

pub fn rotulo(luna: Luna, estado: Estado) -> &'static str {
    match estado {
        Estado::Abierta => luna.nombre(),
        Estado::EnCamino => "SEÑAL",
        Estado::SinSenial => SIN_SENIAL,
    }
}

pub fn detalle(estado: Estado, marca: Marca) -> String {
    match (estado, marca.medalla) {
        (Estado::SinSenial, _) => SIN_SENIAL.to_string(),
        (Estado::EnCamino, _) => SENIAL_RECIBIDA.to_string(),
        (Estado::Abierta, Some(medalla)) => {
            format!("MEDALLA: {} · MEJOR: {}", medalla.nombre(), marca.puntaje)
        }
        (Estado::Abierta, None) => SIN_MEDALLA.to_string(),
    }
}

pub fn orden(luna: Luna, estado: Estado) -> &'static str {
    match estado {
        Estado::Abierta if luna.tiene_historia() => ORDEN_CON_HISTORIA,
        Estado::Abierta => ORDEN_DE_VOLAR,
        Estado::EnCamino => RUTA_EN_PREPARACION,
        Estado::SinSenial => NADIE_RESPONDE,
    }
}
