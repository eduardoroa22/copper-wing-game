use super::sucesos::Suceso;

const PUNTOS_POR_SEGADOR: u32 = 100;
const PUNTOS_POR_SILO: u32 = 25;
const PUNTOS_POR_JEFE: u32 = 1500;
const PUNTOS_POR_SEMILLA: u32 = 50;
const PUNTOS_POR_ESPANTAPAJAROS: u32 = 150;
const PUNTOS_POR_FUMIGADOR: u32 = 250;
const PREMIO_POR_FUMIGADOR_A_TIEMPO: u32 = 150;
const PUNTOS_POR_PUNTO_DEBIL: u32 = 500;
const PUNTOS_POR_LA_COSECHADORA: u32 = 5000;
const PUNTOS_POR_ROCE_HEROICO: u32 = 50;
const PUNTOS_POR_ENGRANAJE_ATASCADO: u32 = 300;
const PUNTOS_POR_REGULADOR_ROTO: u32 = 500;
const PUNTOS_POR_DESGRANADORA: u32 = 200;
const PUNTOS_POR_EMPACADORA: u32 = 400;
const PUNTOS_POR_ESCOTILLA: u32 = 250;
const PUNTOS_POR_TOLVA: u32 = 1000;
const PUNTOS_POR_PACA: u32 = 25;

#[derive(Default)]
pub struct Puntaje {
    actual: u32,
    mejor: u32,
}

impl Puntaje {
    pub fn anotar(&mut self, sucesos: &[Suceso]) {
        self.actual += sucesos.iter().map(puntos_de).sum::<u32>();
        self.mejor = self.mejor.max(self.actual);
    }

    pub fn con_mejor(mejor: u32) -> Self {
        Self { actual: 0, mejor }
    }

    pub fn volver_a(&mut self, puntos: u32) {
        self.actual = puntos;
    }

    pub fn actual(&self) -> u32 {
        self.actual
    }

    pub fn mejor(&self) -> u32 {
        self.mejor
    }
}

fn puntos_de(suceso: &Suceso) -> u32 {
    match suceso {
        Suceso::SegadorDerribado => PUNTOS_POR_SEGADOR,
        Suceso::SiloRoto => PUNTOS_POR_SILO,
        Suceso::JefeDerribado => PUNTOS_POR_JEFE,
        Suceso::SemillaRecogida => PUNTOS_POR_SEMILLA,
        Suceso::EspantapajarosDerribado => PUNTOS_POR_ESPANTAPAJAROS,
        Suceso::FumigadorDerribado => PUNTOS_POR_FUMIGADOR,
        Suceso::FumigadorDerribadoATiempo => PUNTOS_POR_FUMIGADOR + PREMIO_POR_FUMIGADOR_A_TIEMPO,
        Suceso::PuntoDebilRoto | Suceso::BocaAbierta => PUNTOS_POR_PUNTO_DEBIL,
        Suceso::CosechadoraVencida => PUNTOS_POR_LA_COSECHADORA,
        Suceso::RoceHeroico => PUNTOS_POR_ROCE_HEROICO,
        Suceso::EngranajeAtascado => PUNTOS_POR_ENGRANAJE_ATASCADO,
        Suceso::ReguladorRoto => PUNTOS_POR_REGULADOR_ROTO,
        Suceso::DesgranadoraDerribada => PUNTOS_POR_DESGRANADORA,
        Suceso::EmpacadoraDerribada => PUNTOS_POR_EMPACADORA,
        Suceso::EscotillaRota => PUNTOS_POR_ESCOTILLA,
        Suceso::TolvaDerribada => PUNTOS_POR_ESCOTILLA + PUNTOS_POR_TOLVA,
        Suceso::PacaDeshecha => PUNTOS_POR_PACA,
        _ => 0,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{PUNTOS_POR_SEGADOR, PUNTOS_POR_SILO, Puntaje};
    use crate::juego::sucesos::Suceso;

    #[test]
    fn solo_suman_los_derribos_y_los_silos_rotos() {
        let mut puntaje = Puntaje::default();
        puntaje.anotar(&[
            Suceso::Disparo,
            Suceso::SegadorDerribado,
            Suceso::SiloRoto,
            Suceso::GolpeALaNave,
        ]);
        assert_eq!(puntaje.actual(), PUNTOS_POR_SEGADOR + PUNTOS_POR_SILO);
    }

    #[test]
    fn el_mejor_puntaje_sobrevive_al_volver_atras() {
        let mut puntaje = Puntaje::con_mejor(30);
        puntaje.anotar(&[Suceso::SegadorDerribado]);
        puntaje.volver_a(0);
        assert_eq!(puntaje.actual(), 0);
        assert_eq!(puntaje.mejor(), PUNTOS_POR_SEGADOR);
    }

    #[test]
    fn derribar_al_fumigador_a_tiempo_da_cuatrocientos() {
        let mut puntaje = Puntaje::default();
        puntaje.anotar(&[Suceso::FumigadorDerribadoATiempo]);
        assert_eq!(puntaje.actual(), 400);
    }
}
