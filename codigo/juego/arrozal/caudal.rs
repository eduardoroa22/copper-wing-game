use super::NIVEL_DEL_AGUA;
use crate::utilidades::factor_de_suavizado;

const AGILIDAD: f32 = 1.15;
const RAPIDEZ_MAXIMA: f32 = 9.0;

pub struct Caudal {
    nivel: f32,
    meta: f32,
    prisa: f32,
}

impl Default for Caudal {
    fn default() -> Self {
        Self {
            nivel: NIVEL_DEL_AGUA,
            meta: NIVEL_DEL_AGUA,
            prisa: 1.0,
        }
    }
}

impl Caudal {
    pub fn fijar_meta(&mut self, meta: f32) {
        self.meta = meta;
    }

    pub fn apurar(&mut self, prisa: f32) {
        self.prisa = prisa;
    }

    pub fn llenar_hasta(&mut self, nivel: f32) {
        self.nivel = nivel;
        self.meta = nivel;
    }

    pub fn actualizar(&mut self, delta: f32) {
        let paso = (self.meta - self.nivel) * factor_de_suavizado(AGILIDAD * self.prisa, delta);
        let tope = RAPIDEZ_MAXIMA * self.prisa * delta;
        self.nivel += paso.clamp(-tope, tope);
    }

    pub fn nivel(&self) -> f32 {
        self.nivel
    }
}

#[cfg(test)]
mod pruebas {
    use super::Caudal;
    use crate::juego::arrozal::NIVEL_DEL_AGUA;

    #[test]
    fn el_agua_baja_poco_a_poco_y_vuelve_a_su_nivel() {
        let mut caudal = Caudal::default();
        caudal.fijar_meta(NIVEL_DEL_AGUA - 11.0);
        caudal.actualizar(0.1);
        assert!(caudal.nivel() > NIVEL_DEL_AGUA - 1.0);
        for _ in 0..400 {
            caudal.actualizar(1.0 / 60.0);
        }
        assert!((caudal.nivel() - NIVEL_DEL_AGUA + 11.0).abs() < 0.2);
        caudal.fijar_meta(NIVEL_DEL_AGUA);
        for _ in 0..400 {
            caudal.actualizar(1.0 / 60.0);
        }
        assert!((caudal.nivel() - NIVEL_DEL_AGUA).abs() < 0.2);
    }
}
