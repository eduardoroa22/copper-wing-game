use super::Sector;
use super::guion::Frase;
use crate::juego::amenazas::Numero;
use crate::juego::estadisticas::Estadisticas;
use crate::juego::medallas::Umbrales;
use crate::juego::sonidos::TEMA_DE_VUELO;
use crate::motor::Ambiente;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Presencias {
    pub oleadas: bool,
    pub siembra: bool,
    pub minas: bool,
    pub fumigadores: bool,
}

pub trait Itinerario: Sync {
    fn primer_sector(&self) -> Sector;
    fn sector_tras_la_arena(&self) -> Sector;
    fn relevo(&self, sector: Sector, tiempo: f32, con_tutorial: bool) -> Option<Sector>;
    fn presencias(&self, sector: Sector, tiempo: f32, con_tutorial: bool) -> Presencias;
    fn factor_de_velocidad(&self, sector: Sector, tiempo: f32) -> f32;
    fn dialogos(&self, sector: Sector, con_tutorial: bool) -> Vec<(f32, &'static [Frase])>;
    fn programa(&self, sector: Sector, con_tutorial: bool) -> Vec<(f32, Numero)>;
    fn titulo(&self, sector: Sector) -> Option<&'static str>;
    fn aviso_final(&self) -> &'static str;
    fn umbrales(&self) -> Umbrales;
    fn ambiente(&self) -> Ambiente;

    fn tema(&self, _sector: Sector) -> &'static str {
        TEMA_DE_VUELO
    }

    fn tiene_agua(&self) -> bool {
        false
    }

    fn semillas_por_reparacion(&self) -> u32 {
        7
    }

    fn aviso_inicial(&self) -> Option<&'static str> {
        None
    }

    fn logro(&self, estadisticas: &Estadisticas) -> (&'static str, String) {
        let rescate = if estadisticas.mateo_a_salvo {
            "A SALVO"
        } else {
            "SE RETIRÓ"
        };
        ("MATEO", rescate.to_string())
    }
}
