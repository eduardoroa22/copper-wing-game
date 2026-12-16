use super::Sector;
use super::guion::{
    AVISO_FINAL, COSECHADORA, CULTIVOS, ENJAMBRE, FINAL, FUMIGADORES, Frase, SILOS,
    TITULO_DE_CAMPOS, TITULO_DE_COSECHADORA, TITULO_DE_SILOS, TUTORIAL,
};
use super::guion_de_la_arena::{LLEGADA, TITULO_DE_LA_ARENA};
use super::guion_de_la_incursion::{INCURSION, TITULO_DE_INCURSION};
use super::itinerario::{Itinerario, Presencias};
use super::programa_de_verdeluz::programa_de;
use crate::juego::ambiente::ambiente_de_verdeluz;
use crate::juego::amenazas::Numero;
use crate::juego::medallas::Umbrales;
use crate::motor::Ambiente;
use crate::utilidades::avance_entre;

const OLEADAS_CON_TUTORIAL: f32 = 10.0;
const OLEADAS_SIN_TUTORIAL: f32 = 2.5;
const ENJAMBRE_CON_TUTORIAL: f32 = 42.0;
const ENJAMBRE_SIN_TUTORIAL: f32 = 5.0;
const CULTIVOS_CON_TUTORIAL: f32 = 48.0;
const CULTIVOS_SIN_TUTORIAL: f32 = 12.0;
const FUMIGADORES_CON_TUTORIAL: f32 = 60.0;
const FUMIGADORES_SIN_TUTORIAL: f32 = 25.0;
const FUMIGADORES_EN_LOS_SILOS: f32 = 10.0;
const ARENA_CON_TUTORIAL: f32 = 95.0;
const ARENA_SIN_TUTORIAL: f32 = 60.0;
const MINAS_EN_LOS_SILOS: std::ops::Range<f32> = 8.0..66.0;
const DURACION_DE_LOS_SILOS: f32 = 75.0;
const VELOCIDAD_EN_LOS_SILOS: f32 = 1.2;
const CAMBIO_DE_VELOCIDAD: f32 = 3.0;
const UMBRALES: Umbrales = Umbrales {
    plata: 34_000,
    oro: 43_000,
    cobre_s: 51_000,
};

pub struct Verdeluz;

fn segun(con_tutorial: bool, uno: f32, otro: f32) -> f32 {
    if con_tutorial { uno } else { otro }
}

impl Itinerario for Verdeluz {
    fn primer_sector(&self) -> Sector {
        Sector::Campos
    }

    fn sector_tras_la_arena(&self) -> Sector {
        Sector::Silos
    }

    fn relevo(&self, sector: Sector, tiempo: f32, con_tutorial: bool) -> Option<Sector> {
        let (siguiente, momento) = match sector {
            Sector::Campos => (
                Sector::Arena,
                segun(con_tutorial, ARENA_CON_TUTORIAL, ARENA_SIN_TUTORIAL),
            ),
            Sector::Silos => (Sector::Cosechadora, DURACION_DE_LOS_SILOS),
            _ => return None,
        };
        (tiempo >= momento).then_some(siguiente)
    }

    fn presencias(&self, sector: Sector, tiempo: f32, con_tutorial: bool) -> Presencias {
        let desde = |uno, otro| tiempo >= segun(con_tutorial, uno, otro);
        match sector {
            Sector::Campos => Presencias {
                oleadas: desde(OLEADAS_CON_TUTORIAL, OLEADAS_SIN_TUTORIAL),
                siembra: true,
                minas: false,
                fumigadores: desde(FUMIGADORES_CON_TUTORIAL, FUMIGADORES_SIN_TUTORIAL),
            },
            Sector::Silos => Presencias {
                oleadas: true,
                siembra: false,
                minas: MINAS_EN_LOS_SILOS.contains(&tiempo),
                fumigadores: tiempo >= FUMIGADORES_EN_LOS_SILOS,
            },
            _ => Presencias::default(),
        }
    }

    fn factor_de_velocidad(&self, sector: Sector, tiempo: f32) -> f32 {
        let cambio = avance_entre(tiempo, 0.0, CAMBIO_DE_VELOCIDAD);
        let extra = VELOCIDAD_EN_LOS_SILOS - 1.0;
        match sector {
            Sector::Silos => 1.0 + extra * cambio,
            Sector::Cosechadora => VELOCIDAD_EN_LOS_SILOS - extra * cambio,
            _ => 1.0,
        }
    }

    fn dialogos(&self, sector: Sector, con_tutorial: bool) -> Vec<(f32, &'static [Frase])> {
        let en = |uno, otro| segun(con_tutorial, uno, otro);
        match sector {
            Sector::Campos => {
                let tutorial: &'static [Frase] = if con_tutorial { &TUTORIAL } else { &[] };
                vec![
                    (0.0, tutorial),
                    (en(ENJAMBRE_CON_TUTORIAL, ENJAMBRE_SIN_TUTORIAL), &ENJAMBRE),
                    (en(CULTIVOS_CON_TUTORIAL, CULTIVOS_SIN_TUTORIAL), &CULTIVOS),
                    (
                        en(FUMIGADORES_CON_TUTORIAL, FUMIGADORES_SIN_TUTORIAL),
                        &FUMIGADORES,
                    ),
                ]
            }
            Sector::Arena => vec![(0.0, &LLEGADA)],
            Sector::Silos => vec![(0.0, &SILOS)],
            Sector::Cosechadora => vec![(0.0, &COSECHADORA)],
            Sector::Incursion => vec![(0.0, &INCURSION)],
            Sector::Final => vec![(0.0, &FINAL)],
            Sector::Espejos | Sector::Esclusas | Sector::Laguna => Vec::new(),
        }
    }

    fn programa(&self, sector: Sector, con_tutorial: bool) -> Vec<(f32, Numero)> {
        programa_de(sector, con_tutorial)
    }

    fn titulo(&self, sector: Sector) -> Option<&'static str> {
        match sector {
            Sector::Campos => Some(TITULO_DE_CAMPOS),
            Sector::Arena => Some(TITULO_DE_LA_ARENA),
            Sector::Silos => Some(TITULO_DE_SILOS),
            Sector::Cosechadora => Some(TITULO_DE_COSECHADORA),
            Sector::Incursion => Some(TITULO_DE_INCURSION),
            Sector::Final | Sector::Espejos | Sector::Esclusas | Sector::Laguna => None,
        }
    }

    fn aviso_final(&self) -> &'static str {
        AVISO_FINAL
    }

    fn umbrales(&self) -> Umbrales {
        UMBRALES
    }

    fn ambiente(&self) -> Ambiente {
        ambiente_de_verdeluz()
    }
}
