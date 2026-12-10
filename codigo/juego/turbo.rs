use crate::utilidades::factor_de_suavizado;

const VELOCIDAD_DE_CRUCERO: f32 = 70.0;
const VELOCIDAD_MAXIMA: f32 = 150.0;
const RAPIDEZ_DE_CAMBIO: f32 = 3.0;

#[derive(Default)]
pub struct Turbo {
    nivel: f32,
}

impl Turbo {
    pub fn actualizar(&mut self, esta_pedido: bool, delta: f32) {
        let objetivo = if esta_pedido { 1.0 } else { 0.0 };
        self.nivel += (objetivo - self.nivel) * factor_de_suavizado(RAPIDEZ_DE_CAMBIO, delta);
    }

    pub fn nivel(&self) -> f32 {
        self.nivel
    }

    pub fn velocidad_de_avance(&self) -> f32 {
        VELOCIDAD_DE_CRUCERO + (VELOCIDAD_MAXIMA - VELOCIDAD_DE_CRUCERO) * self.nivel
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Turbo, VELOCIDAD_DE_CRUCERO, VELOCIDAD_MAXIMA};

    #[test]
    fn el_turbo_sube_y_baja_la_velocidad() {
        let mut turbo = Turbo::default();
        assert_eq!(turbo.velocidad_de_avance(), VELOCIDAD_DE_CRUCERO);
        turbo.actualizar(true, 10.0);
        assert!(turbo.velocidad_de_avance() > VELOCIDAD_MAXIMA - 1.0);
        turbo.actualizar(false, 10.0);
        assert!(turbo.velocidad_de_avance() < VELOCIDAD_DE_CRUCERO + 1.0);
    }
}
