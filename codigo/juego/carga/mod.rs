mod fijacion;
mod gatillo;
mod tiros;

use glam::Vec3;

use super::amenazas::Blanco;
use super::arena::Traslado;
use super::morro::LineaDeTiro;
use super::sucesos::Suceso;

pub use fijacion::seguir;
pub use gatillo::{Gatillo, ModoDeDisparo};
pub use tiros::TirosCargados;

pub const DURACION_DE_LA_CARGA: f32 = 0.6;

#[cfg(test)]
pub fn blanco_en_la_mira(linea: LineaDeTiro, blancos: &[Blanco]) -> Option<Blanco> {
    fijacion::fijar(linea, blancos, None, 0.0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Liberacion {
    pub blanco: Option<Vec3>,
}

#[derive(Default)]
pub struct Carga {
    progreso: f32,
    activa: bool,
    fijado: Option<Blanco>,
    reloj: f32,
}

impl Carga {
    pub fn actualizar(
        &mut self,
        sostiene: bool,
        admite: bool,
        linea: LineaDeTiro,
        blancos: &[Blanco],
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) -> Option<Liberacion> {
        self.reloj += delta;
        if sostiene && (self.activa || admite) {
            if !self.activa {
                self.activa = true;
                self.progreso = 0.0;
                sucesos.push(Suceso::CargaIniciada);
            }
            self.progreso = (self.progreso + delta / DURACION_DE_LA_CARGA).min(1.0);
            self.reapuntar(linea, blancos, delta, sucesos);
            return None;
        }
        if !self.activa {
            return None;
        }
        let lista = self.progreso >= 1.0;
        let blanco = self.fijado.take().map(|blanco| blanco.centro);
        self.activa = false;
        self.progreso = 0.0;
        lista.then_some(Liberacion { blanco })
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        if let Some(blanco) = &mut self.fijado {
            blanco.centro = traslado.solidario(blanco.centro);
            blanco.velocidad = traslado.girar(blanco.velocidad);
        }
    }

    pub fn cancelar(&mut self) {
        self.activa = false;
        self.progreso = 0.0;
        self.fijado = None;
    }

    pub fn progreso(&self) -> Option<f32> {
        self.activa.then_some(self.progreso)
    }

    pub fn fijado(&self) -> Option<Blanco> {
        self.fijado.filter(|_| self.activa)
    }

    pub fn reloj(&self) -> f32 {
        self.reloj
    }

    fn reapuntar(
        &mut self,
        linea: LineaDeTiro,
        blancos: &[Blanco],
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        let previo = self.fijado.map(|blanco| blanco.centro);
        let nuevo = fijacion::fijar(linea, blancos, previo, delta);
        let cambia = match (self.fijado, nuevo) {
            (None, Some(_)) => true,
            (Some(antes), Some(ahora)) => fijacion::seguir(antes.centro, &[ahora], delta).is_none(),
            _ => false,
        };
        if cambia {
            sucesos.push(Suceso::BlancoFijado);
        }
        self.fijado = nuevo;
    }
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::{Carga, DURACION_DE_LA_CARGA};
    use crate::juego::amenazas::Blanco;
    use crate::juego::morro::LineaDeTiro;
    use crate::juego::sucesos::Suceso;

    const LINEA: LineaDeTiro = LineaDeTiro {
        origen: Vec3::ZERO,
        rumbo: Vec3::NEG_Z,
    };
    const CUADRO: f32 = 1.0 / 60.0;

    #[test]
    fn soltar_antes_de_tiempo_no_dispara_y_a_tiempo_lanza_al_blanco_fijado() {
        let blanco = Blanco {
            centro: Vec3::new(3.0, 0.0, -90.0),
            velocidad: Vec3::ZERO,
            radio: 1.5,
        };
        let mut carga = Carga::default();
        let mut sucesos = Vec::new();
        for _ in 0..10 {
            carga.actualizar(true, true, LINEA, &[blanco], CUADRO, &mut sucesos);
        }
        assert!(
            carga
                .actualizar(false, true, LINEA, &[blanco], CUADRO, &mut sucesos)
                .is_none()
        );
        for _ in 0..(DURACION_DE_LA_CARGA / CUADRO) as u32 + 2 {
            carga.actualizar(true, true, LINEA, &[blanco], CUADRO, &mut sucesos);
        }
        assert_eq!(carga.progreso(), Some(1.0));
        let liberacion = carga.actualizar(false, true, LINEA, &[blanco], CUADRO, &mut sucesos);
        assert_eq!(
            liberacion.and_then(|liberacion| liberacion.blanco),
            Some(blanco.centro)
        );
        assert_eq!(
            sucesos
                .iter()
                .filter(|suceso| **suceso == Suceso::CargaIniciada)
                .count(),
            2
        );
        assert_eq!(
            sucesos
                .iter()
                .filter(|suceso| **suceso == Suceso::BlancoFijado)
                .count(),
            2
        );
    }

    #[test]
    fn sin_calor_libre_no_empieza_a_cargar() {
        let mut carga = Carga::default();
        let mut sucesos = Vec::new();
        carga.actualizar(true, false, LINEA, &[], CUADRO, &mut sucesos);
        assert!(carga.progreso().is_none());
        assert!(sucesos.is_empty());
    }
}
