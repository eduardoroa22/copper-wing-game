const SUBIDA: f32 = 1.0;
const ESPESOR_PLENO: f32 = 5.0;
const BAJADA: f32 = 1.5;
const ENFRIAMIENTO: f32 = 6.0;

#[derive(Default)]
pub struct BancoDeNiebla {
    tiempo: Option<f32>,
    enfriamiento: f32,
}

impl BancoDeNiebla {
    pub fn activar(&mut self) -> bool {
        let libre = self.tiempo.is_none() && self.enfriamiento <= 0.0;
        if libre {
            self.tiempo = Some(0.0);
        }
        libre
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.enfriamiento = (self.enfriamiento - delta).max(0.0);
        let Some(tiempo) = &mut self.tiempo else {
            return;
        };
        *tiempo += delta;
        if *tiempo >= SUBIDA + ESPESOR_PLENO + BAJADA {
            self.tiempo = None;
            self.enfriamiento = ENFRIAMIENTO;
        }
    }

    pub fn densidad(&self) -> f32 {
        let Some(tiempo) = self.tiempo else {
            return 0.0;
        };
        let subida = (tiempo / SUBIDA).min(1.0);
        let bajada = ((SUBIDA + ESPESOR_PLENO + BAJADA - tiempo) / BAJADA).clamp(0.0, 1.0);
        subida.min(bajada)
    }
}

#[cfg(test)]
mod pruebas {
    use super::BancoDeNiebla;

    fn avanzar(banco: &mut BancoDeNiebla, segundos: f32) {
        for _ in 0..(segundos * 60.0).round() as u32 {
            banco.actualizar(1.0 / 60.0);
        }
    }

    #[test]
    fn el_banco_espesa_se_mantiene_y_se_disipa() {
        let mut banco = BancoDeNiebla::default();
        assert_eq!(banco.densidad(), 0.0);
        banco.activar();
        avanzar(&mut banco, 0.5);
        assert!(banco.densidad() > 0.4 && banco.densidad() < 0.6);
        avanzar(&mut banco, 1.5);
        assert_eq!(banco.densidad(), 1.0);
        avanzar(&mut banco, 6.0);
        assert_eq!(banco.densidad(), 0.0);
    }

    #[test]
    fn no_se_acumula_dentro_del_enfriamiento() {
        let mut banco = BancoDeNiebla::default();
        assert!(banco.activar());
        avanzar(&mut banco, 2.0);
        assert!(!banco.activar());
        avanzar(&mut banco, 6.0);
        assert_eq!(banco.densidad(), 0.0);
        banco.activar();
        avanzar(&mut banco, 1.0);
        assert_eq!(banco.densidad(), 0.0);
        avanzar(&mut banco, 6.0);
        banco.activar();
        avanzar(&mut banco, 2.0);
        assert_eq!(banco.densidad(), 1.0);
    }
}
