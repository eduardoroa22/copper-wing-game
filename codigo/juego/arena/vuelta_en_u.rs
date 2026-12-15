use std::f32::consts::PI;

pub const DURACION_DE_LA_VUELTA: f32 = 1.2;
const FRENO_DE_LA_VUELTA: f32 = 0.45;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct VueltaEnU {
    sentido: f32,
    tiempo: f32,
}

impl VueltaEnU {
    pub fn hacia(sentido: f32) -> Self {
        Self {
            sentido: if sentido < 0.0 { -1.0 } else { 1.0 },
            tiempo: 0.0,
        }
    }

    pub fn avanzar(&mut self, delta: f32) -> f32 {
        let antes = recorrido(self.tiempo);
        self.tiempo += delta;
        -self.sentido * PI * (recorrido(self.tiempo) - antes)
    }

    pub fn termino(&self) -> bool {
        self.tiempo >= DURACION_DE_LA_VUELTA
    }

    pub fn factor_de_velocidad(&self) -> f32 {
        let avance = (self.tiempo / DURACION_DE_LA_VUELTA).clamp(0.0, 1.0);
        1.0 - FRENO_DE_LA_VUELTA * (avance * PI).sin()
    }
}

fn recorrido(tiempo: f32) -> f32 {
    let avance = (tiempo / DURACION_DE_LA_VUELTA).clamp(0.0, 1.0);
    avance * avance * (3.0 - 2.0 * avance)
}

#[cfg(test)]
mod pruebas {
    use std::f32::consts::PI;

    use super::VueltaEnU;

    #[test]
    fn la_vuelta_gira_media_circunferencia_hacia_su_lado() {
        for sentido in [-1.0, 1.0] {
            let mut vuelta = VueltaEnU::hacia(sentido);
            let mut total = 0.0;
            while !vuelta.termino() {
                total += vuelta.avanzar(1.0 / 60.0);
            }
            assert!((total + sentido * PI).abs() < 1e-3);
        }
    }
}
