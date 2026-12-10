pub const CARGAS_MAXIMAS: u32 = 2;

const RECARGA_POR_SEGUNDO: f32 = 0.4;

pub struct Derrape {
    cargas: f32,
}

impl Default for Derrape {
    fn default() -> Self {
        Self {
            cargas: CARGAS_MAXIMAS as f32,
        }
    }
}

impl Derrape {
    pub fn actualizar(&mut self, delta: f32) {
        self.cargas = (self.cargas + RECARGA_POR_SEGUNDO * delta).min(CARGAS_MAXIMAS as f32);
    }

    pub fn gastar(&mut self) -> bool {
        let hay_carga = self.cargas >= 1.0;
        if hay_carga {
            self.cargas -= 1.0;
        }
        hay_carga
    }

    pub fn llenar(&mut self) {
        self.cargas = CARGAS_MAXIMAS as f32;
    }

    pub fn llenado(&self) -> f32 {
        self.cargas / CARGAS_MAXIMAS as f32
    }
}

#[cfg(test)]
mod pruebas {
    use super::{CARGAS_MAXIMAS, Derrape};

    #[test]
    fn las_cargas_se_gastan_y_se_recargan_solas() {
        let mut derrape = Derrape::default();
        for _ in 0..CARGAS_MAXIMAS {
            assert!(derrape.gastar());
        }
        assert!(!derrape.gastar());
        derrape.actualizar(1.0);
        assert!(!derrape.gastar());
        derrape.actualizar(2.0);
        assert!(derrape.gastar());
        derrape.actualizar(100.0);
        assert_eq!(derrape.llenado(), 1.0);
    }
}
