use glam::Mat4;

use super::animacion::{Actuacion, Clip, Movimiento, Postura};

pub const HUESOS_MAXIMOS: usize = 96;

pub type Paleta = [Mat4; HUESOS_MAXIMOS];

#[derive(Clone)]
pub struct Hueso {
    pub casilla: usize,
    pub padre: Option<usize>,
    pub previa: Mat4,
    pub reposo: Postura,
    pub inversa: Mat4,
}

#[derive(Clone)]
pub struct Esqueleto {
    pub huesos: Vec<Hueso>,
    pub clips: Vec<Clip>,
    pub normalizacion: Mat4,
}

impl Esqueleto {
    pub fn clip(&self, nombre: &str) -> Option<&Clip> {
        self.clips
            .iter()
            .find(|clip| clip.nombre.starts_with(nombre))
    }

    pub fn paleta(&self, actuacion: &Actuacion) -> Paleta {
        let mut paleta = [Mat4::IDENTITY; HUESOS_MAXIMOS];
        let mut globales: Vec<Mat4> = Vec::with_capacity(self.huesos.len());
        let desnormalizacion = self.normalizacion.inverse();
        for (indice, hueso) in self.huesos.iter().enumerate() {
            let padre = hueso.padre.map_or(Mat4::IDENTITY, |padre| globales[padre]);
            let global = padre * hueso.previa * self.postura(indice, actuacion).matriz();
            globales.push(global);
            paleta[hueso.casilla] = self.normalizacion * global * hueso.inversa * desnormalizacion;
        }
        paleta
    }

    fn postura(&self, indice: usize, actuacion: &Actuacion) -> Postura {
        let base = self.postura_de(indice, &actuacion.base);
        match &actuacion.siguiente {
            Some((siguiente, avance)) => base.mezclar(&self.postura_de(indice, siguiente), *avance),
            None => base,
        }
    }

    fn postura_de(&self, indice: usize, movimiento: &Movimiento) -> Postura {
        let reposo = &self.huesos[indice].reposo;
        self.clip(movimiento.nombre).map_or(*reposo, |clip| {
            clip.postura(indice, movimiento.instante, reposo)
        })
    }
}

#[cfg(test)]
#[path = "pruebas_de_esqueletos.rs"]
mod pruebas;
