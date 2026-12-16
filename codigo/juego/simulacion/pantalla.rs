use super::Simulacion;
use crate::juego::ambiente::ambiente_del_interior;
use crate::juego::drenadora::Drenadora;
use crate::juego::fumigadores::PROFUNDIDAD_DEL_FUMIGADOR;
use crate::juego::propulsor::Vuelo;
use crate::motor::{Ambiente, Camara, Cielo, Interfaz};

const RITMO_DEL_PARPADEO: f32 = 4.0;
const PARTE_ENCENDIDA: f32 = 0.6;
const INTENSIDAD_APAGADA: f32 = 0.3;
const ALTURA_DEL_OJO: f32 = 2.0;
const ALEJAMIENTO_DEL_OJO: f32 = 9.0;
const ALTURA_MAXIMA_DEL_FLANCO: f32 = 0.8;
const BORDE_DE_ABAJO: usize = 3;
const ANCHO_DE_LA_RETAGUARDIA: f32 = 30.0;

impl Simulacion {
    pub fn vuelo_del_propulsor(&self) -> Option<Vuelo> {
        let nave = &self.nave;
        let vuela = !nave.esta_derribada() && !self.nivel.esta_terminado();
        vuela.then(|| Vuelo {
            nave: nave.transformacion(),
            planta: &self.aeronave.ficha().planta,
            intensidad: nave.empuje(),
            turbo: self.turbo.nivel(),
            giro: nave.empuje(),
            acrobacia: nave.esta_derrapando() || nave.maniobra().is_some(),
        })
    }

    pub fn anotar_efectos_en(&self, interfaz: &mut Interfaz) {
        interfaz.bruma = self.efectos.bruma();
        if self.arrozal.is_some() {
            interfaz.avisos_de_borde[BORDE_DE_ABAJO] = 0.0;
        }
        self.anotar_la_incursion_en(interfaz);
        let encendido = (self.persecucion.tiempo() * RITMO_DEL_PARPADEO).fract() < PARTE_ENCENDIDA;
        let intensidad = if encendido { 1.0 } else { INTENSIDAD_APAGADA };
        self.anotar_la_arena_en(interfaz, intensidad);
        let del_jefe = self.drenadora.as_ref().and_then(Drenadora::aviso_trasero);
        if let Some(lugar) = self.amenazas.aviso_trasero().or(del_jefe) {
            let relativa = (lugar.x - self.persecucion.centro().x) / ANCHO_DE_LA_RETAGUARDIA;
            interfaz.retaguardia = intensidad;
            interfaz.lado_de_retaguardia = relativa.clamp(-1.0, 1.0);
        }
        let Some((sentido, altura)) = self.amenazas.aviso_de_fumigador() else {
            return;
        };
        interfaz.flanco = -sentido * intensidad;
        let camara = self.camara();
        let profundidad = ALEJAMIENTO_DEL_OJO - PROFUNDIDAD_DEL_FUMIGADOR;
        let medio_alto = profundidad * (camara.campo_visual * 0.5).tan();
        let relativa = altura - self.persecucion.centro().y - ALTURA_DEL_OJO;
        interfaz.altura_del_flanco =
            (relativa / medio_alto).clamp(-ALTURA_MAXIMA_DEL_FLANCO, ALTURA_MAXIMA_DEL_FLANCO);
    }

    pub fn camara(&self) -> Camara {
        let turbo = if self.efectos_de_velocidad {
            self.turbo.nivel()
        } else {
            0.0
        };
        let camara = self.persecucion.camara(turbo);
        match &self.arena {
            Some(arena) => arena.mecer(camara, self.nave.posicion().extend(0.0)),
            None => camara,
        }
    }

    pub fn ambiente(&self) -> Ambiente {
        if self.incursion.en_interior() {
            let alcance = self.presupuesto.alcance_de_niebla;
            return ambiente_del_interior(self.incursion.apertura_de_salida(), alcance);
        }
        let ambiente = Ambiente {
            banco_de_niebla: self.banco.densidad(),
            ..self.nivel.itinerario().ambiente()
        };
        if let Some(arrozal) = &self.arrozal {
            return Ambiente {
                cielo: Cielo::con_el_horizonte_de(&self.camara()),
                agua: Some(arrozal.agua()),
                ..ambiente
            };
        }
        match &self.arena {
            Some(arena) => arena.orientar(ambiente),
            None => ambiente,
        }
    }
}
