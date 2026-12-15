use glam::{Mat4, Vec3};

use super::arena::Traslado;
use super::chispas::Chispas;
use crate::utilidades::Azar;

pub const DURACION_DE_LA_LLUVIA: f32 = 9.0;
const SEMILLAS_POR_SEGUNDO: f32 = 45.0;
const ZONA_MINIMA: Vec3 = Vec3::new(-55.0, 26.0, -170.0);
const ZONA_MAXIMA: Vec3 = Vec3::new(55.0, 44.0, -15.0);
const CAIDA: Vec3 = Vec3::new(0.0, -4.0, 0.0);
const DURACION_DE_SEMILLA: f32 = 2.6;
const TAMANIO_DE_SEMILLA: f32 = 1.7;
const SEMILLA_DEL_AZAR: u32 = 1234;

pub struct LluviaDeSemillas {
    semillas: Chispas,
    azar: Azar,
    restante: f32,
    pendientes: f32,
}

impl Default for LluviaDeSemillas {
    fn default() -> Self {
        Self {
            semillas: Chispas::nuevas(SEMILLA_DEL_AZAR),
            azar: Azar::nuevo(SEMILLA_DEL_AZAR),
            restante: 0.0,
            pendientes: 0.0,
        }
    }
}

impl LluviaDeSemillas {
    pub fn empezar(&mut self) {
        self.restante = DURACION_DE_LA_LLUVIA;
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.semillas.ajustar_densidad(densidad);
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        self.semillas.trasladar(traslado);
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.semillas.transformaciones()
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        self.semillas.actualizar(velocidad_de_avance, delta);
        if self.restante > 0.0 {
            self.restante -= delta;
            self.pendientes += SEMILLAS_POR_SEGUNDO * delta;
        }
        while self.pendientes >= 1.0 {
            self.pendientes -= 1.0;
            let lugar = Vec3::new(
                self.azar.entre(ZONA_MINIMA.x, ZONA_MAXIMA.x),
                self.azar.entre(ZONA_MINIMA.y, ZONA_MAXIMA.y),
                self.azar.entre(ZONA_MINIMA.z, ZONA_MAXIMA.z),
            );
            self.semillas
                .soltar(lugar, CAIDA, DURACION_DE_SEMILLA, TAMANIO_DE_SEMILLA);
        }
    }
}
