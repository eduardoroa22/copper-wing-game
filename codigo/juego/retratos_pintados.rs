use std::f32::consts::TAU;

use glam::Vec2;

use super::boca::Boca;
use super::gestos::{Gesto, GestoDeMateo, GestoDeRo};
use super::laminas::cargar_si_existe;
use super::radio::MARCO_DEL_RETRATO;
use super::transmisiones::{Hablante, Semblante};
use crate::motor::{Almacen, IdIlustracion, Ilustracion};

const PERIODO_DE_LA_RESPIRACION: f32 = 4.2;
const ZOOM_DE_LA_RESPIRACION: f32 = 0.02;
const ELEVACION_DE_LA_RESPIRACION: f32 = 0.004;
const VAIVEN_DE_RO: f32 = 0.006;
const PERIODO_DEL_VAIVEN: f32 = 7.0;
const ZOOM_DE_BRUJULA: f32 = 1.04;
const FLOTACION_DE_BRUJULA: f32 = 0.014;
const PERIODO_DE_LA_FLOTACION: f32 = 2.8;
const DERIVA_DE_BRUJULA: f32 = 0.005;
const PERIODO_DE_LA_DERIVA: f32 = 4.6;
const DURACION_DEL_FUNDIDO: f32 = 0.25;
const RECORTE_DE_RO: [f32; 4] = [0.04, 0.0, 0.88, 0.84];
const ZOOM_AL_HABLAR: f32 = 0.018;
const IMAGEN_ENTERA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

#[derive(Clone, Copy, Default)]
pub struct RetratosPintados {
    ro: [Option<IdIlustracion>; 4],
    brujula: [Option<IdIlustracion>; 4],
    mateo: [Option<IdIlustracion>; 4],
    bocas_de_ro: [[Option<IdIlustracion>; 3]; 4],
    bocas_de_mateo: [[Option<IdIlustracion>; 3]; 4],
}

impl RetratosPintados {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        let mut retratos = Self::default();
        for gesto in Gesto::todos() {
            *retratos.casilla(gesto) = cargar_si_existe(almacen, &archivo_de(gesto));
            for boca in Boca::TODAS
                .into_iter()
                .filter(|boca| *boca != boca_natural(gesto))
            {
                if let Some(casilla) = retratos.casilla_de_la_boca(gesto, boca) {
                    *casilla = cargar_si_existe(almacen, &archivo_de_la_boca(gesto, boca));
                }
            }
        }
        retratos
    }

    pub fn de(&self, gesto: Gesto) -> Option<IdIlustracion> {
        self.propia(gesto)
            .or_else(|| self.propia(Gesto::por_defecto(gesto.hablante())))
    }

    pub fn ilustraciones(&self, semblante: &Semblante) -> Option<Vec<Ilustracion>> {
        let quieto = self.de(semblante.gesto)?;
        let actual = self
            .hablando(semblante.gesto, semblante.boca)
            .unwrap_or(quieto);
        let hablante = semblante.gesto.hablante();
        let (zoom, desplazamiento) = vida_del_retrato(hablante, semblante.reloj);
        let zoom = zoom + impulso_al_hablar(hablante, semblante.boca);
        let base = Ilustracion {
            zoom,
            desplazamiento,
            recorte: recorte_de(hablante),
            ..Ilustracion::en_recuadro(actual, MARCO_DEL_RETRATO)
        };
        let fundido = opacidad_del_fundido(semblante.tiempo);
        let previa = semblante
            .anterior
            .filter(|_| fundido < 1.0)
            .and_then(|gesto| self.de(gesto))
            .filter(|id| *id != quieto);
        Some(match previa {
            Some(id) => vec![
                Ilustracion { id, ..base },
                Ilustracion {
                    opacidad: fundido,
                    ..base
                },
            ],
            None => vec![base],
        })
    }

    fn propia(&self, gesto: Gesto) -> Option<IdIlustracion> {
        match gesto {
            Gesto::Ro(gesto) => self.ro[gesto as usize],
            Gesto::Brujula(gesto) => self.brujula[gesto as usize],
            Gesto::Mateo(gesto) => self.mateo[gesto as usize],
        }
    }

    fn hablando(&self, gesto: Gesto, boca: Boca) -> Option<IdIlustracion> {
        match gesto {
            Gesto::Ro(gesto) => self.bocas_de_ro[gesto as usize][boca as usize],
            Gesto::Mateo(gesto) => self.bocas_de_mateo[gesto as usize][boca as usize],
            Gesto::Brujula(_) => None,
        }
    }

    fn casilla_de_la_boca(
        &mut self,
        gesto: Gesto,
        boca: Boca,
    ) -> Option<&mut Option<IdIlustracion>> {
        match gesto {
            Gesto::Ro(gesto) => Some(&mut self.bocas_de_ro[gesto as usize][boca as usize]),
            Gesto::Mateo(gesto) => Some(&mut self.bocas_de_mateo[gesto as usize][boca as usize]),
            Gesto::Brujula(_) => None,
        }
    }

    fn casilla(&mut self, gesto: Gesto) -> &mut Option<IdIlustracion> {
        match gesto {
            Gesto::Ro(gesto) => &mut self.ro[gesto as usize],
            Gesto::Brujula(gesto) => &mut self.brujula[gesto as usize],
            Gesto::Mateo(gesto) => &mut self.mateo[gesto as usize],
        }
    }
}

fn archivo_de(gesto: Gesto) -> String {
    format!(
        "retrato_{}_{}.jpg",
        gesto.nombre_del_hablante(),
        gesto.nombre()
    )
}

fn boca_natural(gesto: Gesto) -> Boca {
    match gesto {
        Gesto::Ro(GestoDeRo::Decidida | GestoDeRo::Alerta) | Gesto::Mateo(GestoDeMateo::Herido) => {
            Boca::Media
        }
        Gesto::Mateo(GestoDeMateo::Apurado | GestoDeMateo::Risa) => Boca::Abierta,
        _ => Boca::Cerrada,
    }
}

fn archivo_de_la_boca(gesto: Gesto, boca: Boca) -> String {
    format!(
        "retrato_{}_{}_{}.jpg",
        gesto.nombre_del_hablante(),
        gesto.nombre(),
        boca.nombre()
    )
}

fn impulso_al_hablar(hablante: Hablante, boca: Boca) -> f32 {
    match hablante {
        Hablante::Brujula => ZOOM_AL_HABLAR * boca as u8 as f32 * 0.5,
        Hablante::Ro | Hablante::Mateo => 0.0,
    }
}

fn recorte_de(hablante: Hablante) -> [f32; 4] {
    match hablante {
        Hablante::Ro => RECORTE_DE_RO,
        Hablante::Brujula | Hablante::Mateo => IMAGEN_ENTERA,
    }
}

fn onda(reloj: f32, periodo: f32) -> f32 {
    (reloj * TAU / periodo).sin()
}

fn vida_del_retrato(hablante: Hablante, reloj: f32) -> (f32, Vec2) {
    match hablante {
        Hablante::Ro | Hablante::Mateo => {
            let respiracion = 0.5 - 0.5 * (reloj * TAU / PERIODO_DE_LA_RESPIRACION).cos();
            let vaiven = VAIVEN_DE_RO * onda(reloj, PERIODO_DEL_VAIVEN);
            (
                1.0 + ZOOM_DE_LA_RESPIRACION * respiracion,
                Vec2::new(vaiven, ELEVACION_DE_LA_RESPIRACION * respiracion),
            )
        }
        Hablante::Brujula => (
            ZOOM_DE_BRUJULA,
            Vec2::new(
                DERIVA_DE_BRUJULA * onda(reloj, PERIODO_DE_LA_DERIVA),
                FLOTACION_DE_BRUJULA * onda(reloj, PERIODO_DE_LA_FLOTACION),
            ),
        ),
    }
}

fn opacidad_del_fundido(tiempo: f32) -> f32 {
    let avance = (tiempo / DURACION_DEL_FUNDIDO).clamp(0.0, 1.0);
    avance * avance * (3.0 - 2.0 * avance)
}

#[cfg(test)]
#[path = "pruebas_de_retratos_pintados.rs"]
mod pruebas;
