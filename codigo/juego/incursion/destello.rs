const SUBIDA: f32 = 0.18;
const FIN_DE_LA_MESETA: f32 = 0.30;
const FIN: f32 = 0.95;
const COLOR_DE_ENTRADA: [f32; 3] = [1.0, 0.62, 0.24];
const COLOR_DE_LA_MESETA: [f32; 3] = [1.0, 0.84, 0.56];
const COLOR_DE_SALIDA: [f32; 3] = [1.0, 0.94, 0.72];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paso {
    Entrada,
    Salida,
}

pub struct DestelloDeTransicion {
    tiempo: Option<f32>,
    paso: Paso,
    corto: bool,
}

impl DestelloDeTransicion {
    pub fn apagado() -> Self {
        Self {
            tiempo: None,
            paso: Paso::Entrada,
            corto: true,
        }
    }

    pub fn encender(&mut self, paso: Paso) {
        self.tiempo = Some(0.0);
        self.paso = paso;
        self.corto = false;
    }

    pub fn encender_tras_el_corte(&mut self, paso: Paso) {
        self.tiempo = Some(FIN_DE_LA_MESETA);
        self.paso = paso;
        self.corto = true;
    }

    pub fn actualizar(&mut self, delta: f32) -> Option<Paso> {
        let tiempo = self.tiempo.as_mut()?;
        *tiempo += delta;
        let ahora = *tiempo;
        if ahora >= FIN {
            self.tiempo = None;
        }
        if !self.corto && ahora >= SUBIDA {
            self.corto = true;
            return Some(self.paso);
        }
        None
    }

    pub fn esta_encendido(&self) -> bool {
        self.tiempo.is_some()
    }

    pub fn opacidad(&self) -> f32 {
        let Some(tiempo) = self.tiempo else {
            return 0.0;
        };
        if tiempo < SUBIDA {
            let avance = tiempo / SUBIDA;
            return avance * avance * (3.0 - 2.0 * avance);
        }
        if tiempo < FIN_DE_LA_MESETA {
            return 1.0;
        }
        let caida = ((tiempo - FIN_DE_LA_MESETA) / (FIN - FIN_DE_LA_MESETA)).min(1.0);
        (1.0 - caida) * (1.0 - caida)
    }

    pub fn velo(&self) -> [f32; 4] {
        let opacidad = self.opacidad();
        let base = match self.paso {
            Paso::Entrada => COLOR_DE_ENTRADA,
            Paso::Salida => COLOR_DE_SALIDA,
        };
        let [rojo, verde, azul] = std::array::from_fn(|canal| {
            base[canal] + (COLOR_DE_LA_MESETA[canal] - base[canal]) * opacidad * 0.5
        });
        [rojo, verde, azul, opacidad]
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DestelloDeTransicion, FIN, Paso, SUBIDA};

    #[test]
    fn el_corte_ocurre_una_sola_vez_con_la_pantalla_tapada() {
        let mut destello = DestelloDeTransicion::apagado();
        assert_eq!(destello.opacidad(), 0.0);
        destello.encender(Paso::Entrada);
        let mut cortes = 0;
        let mut tiempo = 0.0;
        while destello.esta_encendido() {
            tiempo += 1.0 / 60.0;
            if destello.actualizar(1.0 / 60.0) == Some(Paso::Entrada) {
                cortes += 1;
                assert!(tiempo >= SUBIDA);
                assert!(destello.opacidad() > 0.99);
            }
        }
        assert_eq!(cortes, 1);
        assert!(tiempo >= FIN);
        assert_eq!(destello.velo()[3], 0.0);
    }

    #[test]
    fn tras_el_corte_solo_queda_la_cola() {
        let mut destello = DestelloDeTransicion::apagado();
        destello.encender_tras_el_corte(Paso::Entrada);
        assert!(destello.opacidad() > 0.99);
        for _ in 0..60 {
            assert_eq!(destello.actualizar(1.0 / 60.0), None);
        }
        assert!(!destello.esta_encendido());
    }
}
