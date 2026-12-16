mod ondas;
mod particulas;
#[cfg(test)]
mod pruebas;
mod recetas;

use glam::{Mat4, Vec3};

use ondas::Ondas;
use particulas::{Clase, Particula, Particulas};
pub use recetas::Estallido;
use recetas::Receta;

use super::arena::Traslado;
use crate::motor::{Cinta, Resplandor};
use crate::utilidades::Azar;

const SEMILLA: u32 = 5151;
const DENSIDAD_MINIMA: f32 = 0.25;
const CALMA_DEL_DESLUMBRE: f32 = 0.9;
const RADIO_QUE_DESLUMBRA: f32 = 7.0;
const BRILLO_MINIMO: f32 = 0.16;

pub struct Explosiones {
    particulas: Particulas,
    ondas: Ondas,
    azar: Azar,
    densidad: f32,
    deslumbre: f32,
}

impl Default for Explosiones {
    fn default() -> Self {
        Self {
            particulas: Particulas::default(),
            ondas: Ondas::default(),
            azar: Azar::nuevo(SEMILLA),
            densidad: 1.0,
            deslumbre: 0.0,
        }
    }
}

impl Explosiones {
    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = densidad.clamp(DENSIDAD_MINIMA, 1.0);
        self.particulas.ajustar_densidad(self.densidad);
    }

    pub fn encender(&mut self, estallido: Estallido, lugar: Vec3) {
        let mut receta = estallido.receta();
        receta.brillo *= (1.0 - self.deslumbre).max(BRILLO_MINIMO);
        self.deslumbre = (self.deslumbre + receta.radio / RADIO_QUE_DESLUMBRA * 0.5).min(1.0);
        for (clase, cantidad) in [
            (Clase::Humo, receta.humo),
            (Clase::Fuego, receta.fuego),
            (Clase::Brasa, receta.brasas),
            (Clase::Metralla, receta.metralla),
            (Clase::Gota, receta.gotas),
        ] {
            let cantidad = (cantidad as f32 * self.densidad).ceil() as usize;
            for _ in 0..cantidad {
                let particula = self.nueva(clase, &receta, lugar);
                self.particulas.soltar(particula);
            }
        }
        for onda in 0..receta.ondas {
            self.ondas
                .abrir(lugar, receta.radio, onda, receta.tinte, receta.brillo);
        }
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        self.particulas.trasladar(traslado);
        self.ondas.trasladar(traslado);
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        self.deslumbre = (self.deslumbre - CALMA_DEL_DESLUMBRE * delta).max(0.0);
        self.particulas.actualizar(velocidad_de_avance, delta);
        self.ondas.actualizar(velocidad_de_avance, delta);
    }

    pub fn deslumbre(&self) -> f32 {
        self.deslumbre
    }

    pub fn resplandores(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.particulas.resplandores()
    }

    pub fn cintas(&self) -> impl Iterator<Item = Cinta> + '_ {
        self.ondas.cintas()
    }

    pub fn metralla(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.particulas.metralla()
    }

    fn nueva(&mut self, clase: Clase, receta: &Receta, lugar: Vec3) -> Particula {
        let mut entre = |minimo, maximo| self.azar.entre(minimo, maximo);
        let rumbo =
            Vec3::new(entre(-1.0, 1.0), entre(-1.0, 1.0), entre(-1.0, 1.0)).normalize_or(Vec3::Y);
        let radio = receta.radio;
        let (empuje, vida, desde, hasta, salida) = match clase {
            Clase::Fuego => (
                entre(0.5, 1.5) * radio,
                entre(0.28, 0.6) * receta.duracion,
                entre(0.16, 0.26) * radio,
                entre(0.34, 0.58) * radio,
                entre(0.0, 0.32) * radio,
            ),
            Clase::Humo => (
                entre(0.3, 0.9) * radio,
                entre(0.7, 1.5) * receta.duracion,
                entre(0.18, 0.28) * radio,
                entre(0.5, 0.85) * radio,
                entre(0.05, 0.4) * radio,
            ),
            Clase::Brasa => (
                entre(0.7, 1.6) * receta.fuerza,
                entre(0.45, 1.1),
                entre(0.08, 0.2),
                0.03,
                0.1 * radio,
            ),
            Clase::Metralla => (
                entre(0.5, 1.1) * receta.fuerza,
                entre(0.8, 1.5),
                entre(0.18, 0.5),
                0.16,
                0.1 * radio,
            ),
            Clase::Gota => (
                entre(0.6, 1.3) * receta.fuerza,
                entre(0.35, 0.7),
                entre(0.12, 0.3),
                0.06,
                0.1 * radio,
            ),
        };
        Particula {
            clase,
            lugar: lugar + rumbo * salida,
            velocidad: rumbo * empuje,
            edad: 0.0,
            vida,
            desde,
            hasta,
            giro: entre(-9.0, 9.0),
            tinte: receta.tinte,
            brillo: receta.brillo,
        }
    }
}
