use super::{Estado, Luna};
use crate::juego::medallas::Medalla;
use crate::motor::{guardar_numero, leer_numero};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Marca {
    pub puntaje: u32,
    pub medalla: Option<Medalla>,
}

#[derive(Default)]
pub struct Cuaderno {
    marcas: [Marca; Luna::TODAS.len()],
    estrena_medalla: bool,
    recien_abierta: Option<Luna>,
}

impl Cuaderno {
    pub fn cargar() -> Self {
        Self {
            marcas: Luna::TODAS.map(|luna| Marca {
                puntaje: leer_numero(luna.archivo_del_puntaje()).unwrap_or(0),
                medalla: leer_numero(luna.archivo_de_la_medalla()).and_then(Medalla::desde_clave),
            }),
            ..Self::default()
        }
    }

    pub fn marca(&self, luna: Luna) -> Marca {
        self.marcas[luna.puesto()]
    }

    pub fn esta_completada(&self, luna: Luna) -> bool {
        self.marca(luna).medalla.is_some()
    }

    pub fn estado(&self, luna: Luna) -> Estado {
        let hay_senial = luna
            .previa()
            .is_none_or(|previa| self.esta_completada(previa));
        match (hay_senial, luna.itinerario()) {
            (false, _) => Estado::SinSenial,
            (true, Some(_)) => Estado::Abierta,
            (true, None) => Estado::EnCamino,
        }
    }

    pub fn estrena_medalla(&self) -> bool {
        self.estrena_medalla
    }

    pub fn tomar_la_recien_abierta(&mut self) -> Option<Luna> {
        self.recien_abierta.take()
    }

    pub fn anotar_puntaje(&mut self, luna: Luna, puntaje: u32) -> bool {
        let marca = &mut self.marcas[luna.puesto()];
        let mejora = puntaje > marca.puntaje;
        marca.puntaje = marca.puntaje.max(puntaje);
        mejora
    }

    pub fn anotar_medalla(&mut self, luna: Luna, lograda: Option<Medalla>) -> bool {
        let Some(lograda) = lograda else {
            self.estrena_medalla = false;
            return false;
        };
        let marca = &mut self.marcas[luna.puesto()];
        let anterior = marca.medalla;
        if anterior.is_some_and(|medalla| lograda <= medalla) {
            return false;
        }
        marca.medalla = Some(lograda);
        self.estrena_medalla = true;
        if anterior.is_none() {
            self.recien_abierta = luna.siguiente();
        }
        true
    }

    pub fn guardar_puntaje(&self, luna: Luna) -> bool {
        guardar_numero(luna.archivo_del_puntaje(), self.marca(luna).puntaje).is_ok()
    }

    pub fn guardar_medalla(&self, luna: Luna) -> bool {
        self.marca(luna).medalla.is_some_and(|medalla| {
            guardar_numero(luna.archivo_de_la_medalla(), medalla as u32).is_ok()
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::Cuaderno;
    use crate::juego::lunas::{Estado, Luna};
    use crate::juego::medallas::Medalla;

    #[test]
    fn al_empezar_solo_esta_abierta_verdeluz() {
        let cuaderno = Cuaderno::default();
        assert_eq!(cuaderno.estado(Luna::Verdeluz), Estado::Abierta);
        for luna in [Luna::Vecina, Luna::Seca, Luna::Lejana] {
            assert_eq!(cuaderno.estado(luna), Estado::SinSenial);
        }
    }

    #[test]
    fn completar_verdeluz_da_senial_a_la_vecina_una_sola_vez() {
        let mut cuaderno = Cuaderno::default();
        assert!(cuaderno.anotar_medalla(Luna::Verdeluz, Some(Medalla::Bronce)));
        assert_eq!(cuaderno.estado(Luna::Vecina), Estado::EnCamino);
        assert_eq!(cuaderno.estado(Luna::Seca), Estado::SinSenial);
        assert_eq!(cuaderno.tomar_la_recien_abierta(), Some(Luna::Vecina));
        assert_eq!(cuaderno.tomar_la_recien_abierta(), None);
        cuaderno.anotar_medalla(Luna::Verdeluz, None);
        assert!(cuaderno.anotar_medalla(Luna::Verdeluz, Some(Medalla::Oro)));
        assert_eq!(cuaderno.tomar_la_recien_abierta(), None);
    }

    #[test]
    fn solo_se_anota_lo_que_mejora_y_cada_luna_lleva_lo_suyo() {
        let mut cuaderno = Cuaderno::default();
        assert!(cuaderno.anotar_puntaje(Luna::Verdeluz, 900));
        assert!(!cuaderno.anotar_puntaje(Luna::Verdeluz, 500));
        assert_eq!(cuaderno.marca(Luna::Verdeluz).puntaje, 900);
        assert_eq!(cuaderno.marca(Luna::Vecina).puntaje, 0);
        assert!(cuaderno.anotar_medalla(Luna::Verdeluz, Some(Medalla::Oro)));
        assert!(!cuaderno.anotar_medalla(Luna::Verdeluz, Some(Medalla::Plata)));
        assert!(cuaderno.estrena_medalla());
        assert_eq!(cuaderno.marca(Luna::Verdeluz).medalla, Some(Medalla::Oro));
        cuaderno.anotar_medalla(Luna::Verdeluz, None);
        assert!(!cuaderno.estrena_medalla());
    }

    #[test]
    fn verdeluz_conserva_los_archivos_de_siempre_y_ninguno_se_repite() {
        assert_eq!(Luna::Verdeluz.archivo_del_puntaje(), "mejor_puntaje.txt");
        assert_eq!(Luna::Verdeluz.archivo_de_la_medalla(), "mejor_medalla.txt");
        let mut archivos: Vec<_> = Luna::TODAS
            .iter()
            .flat_map(|luna| [luna.archivo_del_puntaje(), luna.archivo_de_la_medalla()])
            .collect();
        archivos.sort_unstable();
        archivos.dedup();
        assert_eq!(archivos.len(), Luna::TODAS.len() * 2);
    }
}
