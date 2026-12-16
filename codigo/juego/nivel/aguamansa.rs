use super::Sector;
use super::guion::Frase;
use super::guion_de_aguamansa::{
    AVISO_DEL_DRENAJE, ESCLUSAS, LLEGADA_A_AGUAMANSA, TITULO_DE_LAS_ESCLUSAS, TITULO_DE_LOS_ESPEJOS,
};
use super::guion_de_la_drenadora::{
    AVISO_DE_LA_LAGUNA, FINAL_DE_AGUAMANSA, LAGUNA, TITULO_DE_LA_LAGUNA,
};
use super::itinerario::{Itinerario, Presencias};
use super::programa_de_aguamansa;
use crate::juego::ambiente::ambiente_de_los_arrozales;
use crate::juego::amenazas::Numero;
use crate::juego::estadisticas::Estadisticas;
use crate::juego::medallas::Umbrales;
use crate::juego::sonidos::{TEMA_DE_AGUAMANSA, TEMA_DE_LA_DRENADORA};
use crate::motor::Ambiente;
use crate::utilidades::avance_entre;

const PRIMERAS_OLEADAS: f32 = 12.0;
const CALMA_PARA_LA_SIEMBRA: [std::ops::Range<f32>; 2] = [50.0..71.0, 112.0..133.0];
const FUMIGADORES: std::ops::Range<f32> = 74.0..96.0;
const DURACION_DE_LOS_ESPEJOS: f32 = 136.0;
const DURACION_DE_LAS_ESCLUSAS: f32 = 112.0;
const VELOCIDAD_EN_LAS_ESCLUSAS: f32 = 1.06;
const CAMBIO_DE_VELOCIDAD: f32 = 6.0;
const SEMILLAS_POR_REPARACION: u32 = 16;
const UMBRALES: Umbrales = Umbrales {
    plata: 24_000,
    oro: 32_000,
    cobre_s: 40_000,
};

pub struct Aguamansa;

impl Itinerario for Aguamansa {
    fn primer_sector(&self) -> Sector {
        Sector::Espejos
    }

    fn sector_tras_la_arena(&self) -> Sector {
        Sector::Final
    }

    fn relevo(&self, sector: Sector, tiempo: f32, _con_tutorial: bool) -> Option<Sector> {
        let (siguiente, momento) = match sector {
            Sector::Espejos => (Sector::Esclusas, DURACION_DE_LOS_ESPEJOS),
            Sector::Esclusas => (Sector::Laguna, DURACION_DE_LAS_ESCLUSAS),
            _ => return None,
        };
        (tiempo >= momento).then_some(siguiente)
    }

    fn presencias(&self, sector: Sector, tiempo: f32, _con_tutorial: bool) -> Presencias {
        let en_los_espejos = sector == Sector::Espejos;
        let hay_calma = CALMA_PARA_LA_SIEMBRA
            .iter()
            .any(|calma| calma.contains(&tiempo));
        Presencias {
            oleadas: en_los_espejos && tiempo >= PRIMERAS_OLEADAS && !hay_calma,
            fumigadores: en_los_espejos && FUMIGADORES.contains(&tiempo),
            ..Presencias::default()
        }
    }

    fn factor_de_velocidad(&self, sector: Sector, tiempo: f32) -> f32 {
        let cambio = avance_entre(tiempo, 0.0, CAMBIO_DE_VELOCIDAD);
        match sector {
            Sector::Esclusas => 1.0 + (VELOCIDAD_EN_LAS_ESCLUSAS - 1.0) * cambio,
            _ => 1.0,
        }
    }

    fn dialogos(&self, sector: Sector, _con_tutorial: bool) -> Vec<(f32, &'static [Frase])> {
        match sector {
            Sector::Espejos => vec![(0.0, &LLEGADA_A_AGUAMANSA)],
            Sector::Esclusas => vec![(0.0, &ESCLUSAS)],
            Sector::Laguna => vec![(0.0, &LAGUNA)],
            Sector::Final => vec![(0.0, &FINAL_DE_AGUAMANSA)],
            _ => Vec::new(),
        }
    }

    fn programa(&self, sector: Sector, _con_tutorial: bool) -> Vec<(f32, Numero)> {
        match sector {
            Sector::Espejos => programa_de_aguamansa::ESPEJOS.to_vec(),
            Sector::Esclusas => programa_de_aguamansa::ESCLUSAS.to_vec(),
            Sector::Laguna => programa_de_aguamansa::LAGUNA.to_vec(),
            _ => Vec::new(),
        }
    }

    fn titulo(&self, sector: Sector) -> Option<&'static str> {
        match sector {
            Sector::Espejos => Some(TITULO_DE_LOS_ESPEJOS),
            Sector::Esclusas => Some(TITULO_DE_LAS_ESCLUSAS),
            Sector::Laguna => Some(TITULO_DE_LA_LAGUNA),
            _ => None,
        }
    }

    fn tema(&self, sector: Sector) -> &'static str {
        match sector {
            Sector::Laguna => TEMA_DE_LA_DRENADORA,
            _ => TEMA_DE_AGUAMANSA,
        }
    }

    fn aviso_inicial(&self) -> Option<&'static str> {
        Some(AVISO_DEL_DRENAJE)
    }

    fn aviso_final(&self) -> &'static str {
        AVISO_DE_LA_LAGUNA
    }

    fn umbrales(&self) -> Umbrales {
        UMBRALES
    }

    fn ambiente(&self) -> Ambiente {
        ambiente_de_los_arrozales()
    }

    fn tiene_agua(&self) -> bool {
        true
    }

    fn semillas_por_reparacion(&self) -> u32 {
        SEMILLAS_POR_REPARACION
    }

    fn logro(&self, estadisticas: &Estadisticas) -> (&'static str, String) {
        ("ESCLUSAS", estadisticas.esclusas.to_string())
    }
}
