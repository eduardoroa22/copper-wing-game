use super::estadisticas::Estadisticas;
use crate::motor::{guardar_numero, leer_numero};

const ARCHIVO_DE_LA_MEDALLA: &str = "mejor_medalla.txt";
const PUNTOS_PARA_PLATA: u32 = 34_000;
const PUNTOS_PARA_ORO: u32 = 43_000;
const PUNTOS_PARA_COBRE_S: u32 = 51_000;
const PRECISION_PARA_COBRE_S: f32 = 0.55;
const COMBO_PARA_COBRE_S: u32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Medalla {
    Bronce = 1,
    Plata = 2,
    Oro = 3,
    CobreS = 4,
}

impl Medalla {
    pub fn para(puntos: u32, estadisticas: &Estadisticas) -> Self {
        let maestria = estadisticas.precision() >= PRECISION_PARA_COBRE_S
            && estadisticas.combo_maximo >= COMBO_PARA_COBRE_S;
        if puntos >= PUNTOS_PARA_COBRE_S && maestria {
            Medalla::CobreS
        } else if puntos >= PUNTOS_PARA_ORO {
            Medalla::Oro
        } else if puntos >= PUNTOS_PARA_PLATA {
            Medalla::Plata
        } else {
            Medalla::Bronce
        }
    }

    pub fn desde_clave(clave: u32) -> Option<Self> {
        [
            Medalla::Bronce,
            Medalla::Plata,
            Medalla::Oro,
            Medalla::CobreS,
        ]
        .into_iter()
        .find(|medalla| *medalla as u32 == clave)
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Medalla::Bronce => "BRONCE",
            Medalla::Plata => "PLATA",
            Medalla::Oro => "ORO",
            Medalla::CobreS => "COBRE S",
        }
    }

    pub fn color(self) -> [f32; 4] {
        match self {
            Medalla::Bronce => [0.85, 0.5, 0.28, 1.0],
            Medalla::Plata => [0.85, 0.88, 0.92, 1.0],
            Medalla::Oro => [1.0, 0.82, 0.3, 1.0],
            Medalla::CobreS => [0.35, 1.0, 0.88, 1.0],
        }
    }
}

#[derive(Default)]
pub struct Palmares {
    mejor: Option<Medalla>,
    nueva: bool,
}

impl Palmares {
    pub fn cargar() -> Self {
        Self {
            mejor: leer_numero(ARCHIVO_DE_LA_MEDALLA).and_then(Medalla::desde_clave),
            nueva: false,
        }
    }

    pub fn anotar(&mut self, lograda: Option<Medalla>) {
        let Some(lograda) = lograda else {
            self.nueva = false;
            return;
        };
        if self.mejor.is_none_or(|mejor| lograda > mejor) {
            self.mejor = Some(lograda);
            self.nueva = true;
            let _ = guardar_numero(ARCHIVO_DE_LA_MEDALLA, lograda as u32);
        }
    }

    pub fn mejor(&self) -> Option<Medalla> {
        self.mejor
    }

    pub fn es_nueva(&self) -> bool {
        self.nueva
    }
}

#[cfg(test)]
mod pruebas {
    use super::Medalla;
    use crate::juego::estadisticas::Estadisticas;

    #[test]
    fn la_medalla_sube_con_los_puntos_y_cobre_s_pide_punteria_y_combo() {
        let mut estadisticas = Estadisticas::default();
        assert_eq!(Medalla::para(10_000, &estadisticas), Medalla::Bronce);
        assert_eq!(Medalla::para(35_000, &estadisticas), Medalla::Plata);
        assert_eq!(Medalla::para(60_000, &estadisticas), Medalla::Oro);
        estadisticas.disparos = 10;
        estadisticas.aciertos = 7;
        estadisticas.combo_maximo = 4;
        assert_eq!(Medalla::para(60_000, &estadisticas), Medalla::CobreS);
        assert!(Medalla::CobreS > Medalla::Oro);
        assert_eq!(Medalla::desde_clave(3), Some(Medalla::Oro));
        assert_eq!(Medalla::desde_clave(9), None);
    }
}
