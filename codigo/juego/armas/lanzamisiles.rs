use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use super::misiles::{Misiles, mas_calientes};
use super::tipos::TipoDeMisil;
use crate::juego::amenazas::Blanco;
use crate::juego::arena::Traslado;
use crate::juego::hangar::Lanzadera;
use crate::juego::morro::LineaDeTiro;
use crate::juego::sucesos::Suceso;

const SEMIANGULO_DE_FIJACION: f32 = 26.0 * PI / 180.0;
const PAUSA_ENTRE_MISILES: f32 = 0.075;
const REPARTO_DE_LA_RECARGA: f32 = 0.3;
const CRECIDA_AL_RECARGAR: f32 = 0.35;

struct Bastidor {
    lanzadera: &'static Lanzadera,
    esperas: Vec<f32>,
}

struct Orden {
    espera: f32,
    bastidor: usize,
    puesto: usize,
    blanco: Option<Vec3>,
}

#[derive(Default)]
pub struct Lanzamisiles {
    bastidores: Vec<Bastidor>,
    turno: usize,
    ordenes: Vec<Orden>,
    fijados: Vec<Blanco>,
}

impl Bastidor {
    fn listo(&self) -> bool {
        self.esperas.iter().all(|espera| *espera <= 0.0)
    }

    fn cargados(&self) -> usize {
        self.esperas.iter().filter(|espera| **espera <= 0.0).count()
    }
}

impl Lanzamisiles {
    pub fn con(lanzaderas: &'static [Lanzadera]) -> Self {
        Self {
            bastidores: lanzaderas
                .iter()
                .map(|lanzadera| Bastidor {
                    lanzadera,
                    esperas: vec![0.0; lanzadera.puestos.len()],
                })
                .collect(),
            ..Self::default()
        }
    }

    pub fn actualizar(
        &mut self,
        pide: bool,
        nave: Mat4,
        linea: LineaDeTiro,
        blancos: &[Blanco],
        delta: f32,
    ) {
        for espera in self
            .bastidores
            .iter_mut()
            .flat_map(|bastidor| bastidor.esperas.iter_mut())
        {
            *espera = (*espera - delta).max(0.0);
        }
        let rumbo = nave.transform_vector3(Vec3::Z).normalize_or(linea.rumbo);
        let siguiente = self.siguiente_listo();
        self.fijados = siguiente.map_or_else(Vec::new, |indice| {
            let cuantos = self.bastidores[indice].lanzadera.puestos.len();
            mas_calientes(
                linea.origen,
                rumbo,
                blancos,
                SEMIANGULO_DE_FIJACION,
                cuantos,
            )
        });
        if let Some(indice) = siguiente.filter(|_| pide && self.ordenes.is_empty()) {
            self.ordenar_la_salva(indice);
        }
    }

    pub fn soltar(
        &mut self,
        nave: Mat4,
        misiles: &mut Misiles,
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        let rumbo = nave.transform_vector3(Vec3::Z);
        for orden in &mut self.ordenes {
            orden.espera -= delta;
        }
        let bastidores = &mut self.bastidores;
        self.ordenes.retain(|orden| {
            if orden.espera > 0.0 {
                return true;
            }
            let bastidor = &mut bastidores[orden.bastidor];
            let lanzadera = bastidor.lanzadera;
            bastidor.esperas[orden.puesto] =
                lanzadera.recarga + REPARTO_DE_LA_RECARGA * orden.puesto as f32;
            let lugar = nave.transform_point3(lanzadera.puestos[orden.puesto]);
            misiles.lanzar(lanzadera.misil, lugar, rumbo, orden.blanco);
            sucesos.push(Suceso::MisilLanzado);
            false
        });
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for orden in &mut self.ordenes {
            orden.blanco = orden.blanco.map(|blanco| traslado.solidario(blanco));
        }
        for blanco in &mut self.fijados {
            blanco.centro = traslado.solidario(blanco.centro);
        }
    }

    pub fn recargar(&mut self) {
        for bastidor in &mut self.bastidores {
            bastidor.esperas.fill(0.0);
        }
    }

    pub fn fijados(&self) -> &[Blanco] {
        &self.fijados
    }

    pub fn montados(&self) -> impl Iterator<Item = (TipoDeMisil, Vec3, f32)> + '_ {
        self.bastidores.iter().flat_map(|bastidor| {
            let lanzadera = bastidor.lanzadera;
            lanzadera
                .puestos
                .iter()
                .zip(&bastidor.esperas)
                .filter(|(_, espera)| **espera < CRECIDA_AL_RECARGAR)
                .map(move |(puesto, espera)| {
                    (lanzadera.misil, *puesto, 1.0 - espera / CRECIDA_AL_RECARGAR)
                })
        })
    }

    pub fn existencias(&self) -> impl Iterator<Item = (TipoDeMisil, usize, usize)> + '_ {
        self.bastidores.iter().map(|bastidor| {
            (
                bastidor.lanzadera.misil,
                bastidor.cargados(),
                bastidor.esperas.len(),
            )
        })
    }

    fn siguiente_listo(&self) -> Option<usize> {
        let cuantos = self.bastidores.len();
        (0..cuantos)
            .map(|paso| (self.turno + paso) % cuantos)
            .find(|indice| self.bastidores[*indice].listo())
    }

    fn ordenar_la_salva(&mut self, indice: usize) {
        let presas = &self.fijados;
        self.ordenes = (0..self.bastidores[indice].esperas.len())
            .map(|puesto| Orden {
                espera: PAUSA_ENTRE_MISILES * puesto as f32,
                bastidor: indice,
                puesto,
                blanco: (!presas.is_empty()).then(|| presas[puesto % presas.len()].centro),
            })
            .collect();
        self.turno = (indice + 1) % self.bastidores.len();
    }
}
