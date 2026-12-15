use super::{Destreza, Piloto};
use crate::juego::arsenal::linea_de_tiro;
use crate::juego::carga::blanco_en_la_mira;
use crate::juego::simulacion::Simulacion;
use crate::motor::{Entrada, Interfaz, Tecla};

const CALOR_PARA_SOLTAR: f32 = 0.82;
const CALOR_PARA_VOLVER: f32 = 0.4;
const CALOR_PARA_CARGAR: f32 = 0.6;
const RADIO_DEL_GRUPO: f32 = 10.0;

impl Piloto {
    pub(super) fn disparar(&mut self, simulacion: &Simulacion, entrada: &mut Entrada) {
        let mut interfaz = Interfaz::default();
        simulacion.arsenal.anotar_en(&mut interfaz);
        let calor = interfaz.barra_secundaria;
        if calor >= CALOR_PARA_SOLTAR {
            self.deja_enfriar = true;
        } else if calor <= CALOR_PARA_VOLVER {
            self.deja_enfriar = false;
        }
        if self.cargando {
            let carga = simulacion.arsenal.carga();
            let lista = carga.progreso().is_some_and(|progreso| progreso >= 1.0);
            let perdida = carga.progreso().is_none() && calor > CALOR_PARA_CARGAR;
            self.cargando = !(lista && carga.fijado().is_some()) && !perdida;
            if self.cargando {
                entrada.pulsar(Tecla::Space);
            }
            return;
        }
        if calor <= CALOR_PARA_CARGAR && self.vale_la_pena_cargar(simulacion) {
            self.cargando = true;
            entrada.pulsar(Tecla::Space);
            return;
        }
        self.toca = !self.toca;
        if !self.deja_enfriar && self.toca {
            entrada.pulsar(Tecla::Space);
        }
    }

    fn vale_la_pena_cargar(&self, simulacion: &Simulacion) -> bool {
        let grupo_minimo = match self.destreza {
            Destreza::Habil => 2,
            _ => 3,
        };
        let nave = &simulacion.nave;
        let linea = linea_de_tiro(nave.posicion().extend(0.0), nave.morro());
        let blancos = simulacion.blancos_a_tiro();
        blanco_en_la_mira(linea, &blancos).is_some_and(|elegido| {
            blancos
                .iter()
                .filter(|blanco| blanco.centro.distance(elegido.centro) <= RADIO_DEL_GRUPO)
                .count()
                >= grupo_minimo
        })
    }
}
