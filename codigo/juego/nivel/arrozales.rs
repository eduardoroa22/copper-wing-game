use glam::Vec2;

use super::Sector;
use super::guion::{AVISO_FINAL, Frase, brujula, ro_con};
use super::itinerario::{Itinerario, Presencias};
use super::programa_de_verdeluz::{cruce, desde_atras};
use crate::juego::ambiente::ambiente_de_los_arrozales;
use crate::juego::amenazas::Numero;
use crate::juego::coreografia::{EN_FILA, EN_HELICE, EN_V, Lado};
use crate::juego::gestos::GestoDeRo::Decidida;
use crate::juego::medallas::Umbrales;
use crate::motor::Ambiente;

const PRIMERAS_OLEADAS: f32 = 6.0;
const VUELTA_DEL_PROGRAMA: f32 = 36.0;
const VUELTAS: usize = 8;
const TITULO: &str = "PRUEBA · EL AGUA";
const UMBRALES: Umbrales = Umbrales {
    plata: 34_000,
    oro: 43_000,
    cobre_s: 51_000,
};

pub const AGUA: [Frase; 2] = [
    brujula(
        1.5,
        "Vuela a ras del agua: el cañón se enfría tres veces más rápido. En picado, el agua es un muro.",
    ),
    ro_con(8.0, Decidida, "A ras, entonces."),
];

pub struct Arrozales;

impl Itinerario for Arrozales {
    fn primer_sector(&self) -> Sector {
        Sector::Espejos
    }

    fn sector_tras_la_arena(&self) -> Sector {
        Sector::Espejos
    }

    fn relevo(&self, _sector: Sector, _tiempo: f32, _con_tutorial: bool) -> Option<Sector> {
        None
    }

    fn presencias(&self, _sector: Sector, tiempo: f32, _con_tutorial: bool) -> Presencias {
        Presencias {
            oleadas: tiempo >= PRIMERAS_OLEADAS,
            ..Presencias::default()
        }
    }

    fn factor_de_velocidad(&self, _sector: Sector, _tiempo: f32) -> f32 {
        1.0
    }

    fn dialogos(&self, _sector: Sector, _con_tutorial: bool) -> Vec<(f32, &'static [Frase])> {
        vec![(0.0, &AGUA)]
    }

    fn programa(&self, _sector: Sector, _con_tutorial: bool) -> Vec<(f32, Numero)> {
        let vuelta = [
            (
                14.0,
                cruce(
                    Vec2::new(-75.0, -10.0),
                    Vec2::new(75.0, -15.0),
                    Vec2::ZERO,
                    EN_FILA,
                ),
            ),
            (22.0, desde_atras(Lado::Izquierda, EN_V)),
            (31.0, desde_atras(Lado::Derecha, EN_HELICE)),
        ];
        (0..VUELTAS)
            .flat_map(|numero| {
                let inicio = numero as f32 * VUELTA_DEL_PROGRAMA;
                vuelta.map(|(momento, ataque)| (inicio + momento, ataque))
            })
            .collect()
    }

    fn titulo(&self, _sector: Sector) -> Option<&'static str> {
        Some(TITULO)
    }

    fn aviso_final(&self) -> &'static str {
        AVISO_FINAL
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
}
