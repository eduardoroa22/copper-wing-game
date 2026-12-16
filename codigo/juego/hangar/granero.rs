use super::aeronave::Aeronave;
use crate::juego::sucesos::Suceso;
use crate::motor::{guardar_numero, leer_numero};

const ARCHIVO_DE_LAS_SEMILLAS: &str = "semillas.txt";
const ARCHIVO_DE_LAS_NAVES: &str = "naves.txt";
const VARIABLE_DE_DEPURACION: &str = "COPPER_WING_SEMILLAS";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Compra {
    Hecha,
    YaEraTuya,
    Faltan(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Granero {
    semillas: u32,
    compradas: u32,
}

impl Granero {
    pub fn cargar() -> Self {
        let de_prueba = std::env::var(VARIABLE_DE_DEPURACION)
            .ok()
            .and_then(|valor| valor.parse().ok());
        Self {
            semillas: de_prueba
                .or_else(|| leer_numero(ARCHIVO_DE_LAS_SEMILLAS))
                .unwrap_or(0),
            compradas: leer_numero(ARCHIVO_DE_LAS_NAVES).unwrap_or(0),
        }
    }

    pub fn semillas(&self) -> u32 {
        self.semillas
    }

    pub fn tiene(&self, aeronave: Aeronave) -> bool {
        aeronave.ficha().precio == 0 || self.compradas & casilla(aeronave) != 0
    }

    pub fn recoger_de(&mut self, sucesos: &[Suceso]) -> bool {
        let recogidas = sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::SemillaRecogida)
            .count() as u32;
        self.semillas = self.semillas.saturating_add(recogidas);
        recogidas > 0
    }

    pub fn comprar(&mut self, aeronave: Aeronave) -> Compra {
        if self.tiene(aeronave) {
            return Compra::YaEraTuya;
        }
        let precio = aeronave.ficha().precio;
        if self.semillas < precio {
            return Compra::Faltan(precio - self.semillas);
        }
        self.semillas -= precio;
        self.compradas |= casilla(aeronave);
        Compra::Hecha
    }

    pub fn guardar(&self) -> bool {
        let naves = guardar_numero(ARCHIVO_DE_LAS_NAVES, self.compradas).is_ok();
        guardar_numero(ARCHIVO_DE_LAS_SEMILLAS, self.semillas).is_ok() && naves
    }
}

fn casilla(aeronave: Aeronave) -> u32 {
    1 << aeronave as u32
}

#[cfg(test)]
mod pruebas {
    use super::{Compra, Granero};
    use crate::juego::hangar::Aeronave;
    use crate::juego::sucesos::Suceso;

    const SEMILLAS_DE_UNA_PARTIDA: u32 = 20;

    fn con(semillas: u32) -> Granero {
        Granero {
            semillas,
            compradas: 0,
        }
    }

    #[test]
    fn al_empezar_solo_cobre_es_tuya() {
        let granero = Granero::default();
        for aeronave in Aeronave::TODAS {
            assert_eq!(granero.tiene(aeronave), aeronave == Aeronave::Cobre);
        }
    }

    #[test]
    fn solo_las_semillas_recogidas_llenan_el_granero() {
        let mut granero = Granero::default();
        assert!(!granero.recoger_de(&[Suceso::Disparo, Suceso::BidonRecogido]));
        assert!(granero.recoger_de(&[Suceso::SemillaRecogida, Suceso::SemillaRecogida]));
        assert_eq!(granero.semillas(), 2);
    }

    #[test]
    fn comprar_cobra_el_precio_una_sola_vez() {
        let precio = Aeronave::Colibri.ficha().precio;
        let mut granero = con(precio + 3);
        assert_eq!(granero.comprar(Aeronave::Colibri), Compra::Hecha);
        assert_eq!(granero.semillas(), 3);
        assert!(granero.tiene(Aeronave::Colibri) && !granero.tiene(Aeronave::Avispa));
        assert_eq!(granero.comprar(Aeronave::Colibri), Compra::YaEraTuya);
        assert_eq!(granero.semillas(), 3);
    }

    #[test]
    fn sin_semillas_suficientes_no_se_gasta_nada() {
        let precio = Aeronave::Condor.ficha().precio;
        let mut granero = con(precio - 1);
        assert_eq!(granero.comprar(Aeronave::Condor), Compra::Faltan(1));
        assert_eq!(granero.semillas(), precio - 1);
        assert!(!granero.tiene(Aeronave::Condor));
    }

    #[test]
    fn la_primera_nave_llega_en_dos_partidas_y_el_precio_sube_con_el_nivel() {
        let precio = |aeronave: Aeronave| aeronave.ficha().precio;
        assert!(precio(Aeronave::Colibri) <= 2 * SEMILLAS_DE_UNA_PARTIDA);
        for par in Aeronave::TODAS.windows(2) {
            assert!(precio(par[0]) < precio(par[1]));
        }
    }
}
