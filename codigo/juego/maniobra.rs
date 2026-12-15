use std::f32::consts::{PI, TAU};

use super::doble_toque::Toque;

const DURACION_DEL_TIRABUZON: f32 = 0.45;
const DURACION_DEL_LOOPING: f32 = 1.1;
const DURACION_DEL_PICADO: f32 = 0.9;
const ALTURA_DEL_LOOPING: f32 = 9.0;
const HONDURA_DEL_PICADO: f32 = 7.0;
const RETROCESO_DEL_LOOPING: f32 = 1.5;
const CABECEO_DEL_PICADO: f32 = 0.9;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Maniobra {
    Tirabuzon { sentido: f32 },
    Looping,
    Picado,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ejecucion {
    maniobra: Maniobra,
    tiempo: f32,
}

impl Maniobra {
    pub fn desde_toque(toque: Toque) -> Self {
        match toque {
            Toque::Izquierda => Self::Tirabuzon { sentido: -1.0 },
            Toque::Derecha => Self::Tirabuzon { sentido: 1.0 },
            Toque::Arriba => Self::Looping,
            Toque::Abajo => Self::Picado,
        }
    }

    fn duracion(self) -> f32 {
        match self {
            Self::Tirabuzon { .. } => DURACION_DEL_TIRABUZON,
            Self::Looping => DURACION_DEL_LOOPING,
            Self::Picado => DURACION_DEL_PICADO,
        }
    }

    fn desnivel(self) -> f32 {
        match self {
            Self::Tirabuzon { .. } => 0.0,
            Self::Looping => ALTURA_DEL_LOOPING,
            Self::Picado => -HONDURA_DEL_PICADO,
        }
    }
}

impl Ejecucion {
    pub fn nueva(maniobra: Maniobra) -> Self {
        Self {
            maniobra,
            tiempo: 0.0,
        }
    }

    pub fn maniobra(&self) -> Maniobra {
        self.maniobra
    }

    pub fn avanzar(&mut self, delta: f32) -> bool {
        self.tiempo += delta;
        self.tiempo < self.maniobra.duracion()
    }

    pub fn velocidad_vertical(&self) -> Option<f32> {
        let desnivel = self.maniobra.desnivel();
        if desnivel == 0.0 {
            return None;
        }
        let ritmo = TAU / self.maniobra.duracion();
        Some(desnivel * 0.5 * self.fase().sin() * ritmo)
    }

    pub fn cabeceo(&self) -> f32 {
        match self.maniobra {
            Maniobra::Tirabuzon { .. } => 0.0,
            Maniobra::Looping => self.fase(),
            Maniobra::Picado => -CABECEO_DEL_PICADO * self.fase().sin(),
        }
    }

    pub fn alabeo(&self) -> f32 {
        match self.maniobra {
            Maniobra::Tirabuzon { sentido } => -sentido * TAU * suavizar(self.avance()),
            _ => 0.0,
        }
    }

    pub fn adelanto(&self) -> f32 {
        match self.maniobra {
            Maniobra::Looping => -RETROCESO_DEL_LOOPING * self.fase().sin(),
            _ => 0.0,
        }
    }

    fn avance(&self) -> f32 {
        (self.tiempo / self.maniobra.duracion()).clamp(0.0, 1.0)
    }

    fn fase(&self) -> f32 {
        TAU * self.avance()
    }
}

fn suavizar(avance: f32) -> f32 {
    0.5 - 0.5 * (avance * PI).cos()
}

#[cfg(test)]
mod pruebas {
    use std::f32::consts::TAU;

    use super::{Ejecucion, Maniobra};
    use crate::juego::doble_toque::Toque;

    const CUADRO: f32 = 1.0 / 120.0;

    fn recorrer(maniobra: Maniobra) -> (f32, f32, f32, Ejecucion) {
        let mut ejecucion = Ejecucion::nueva(maniobra);
        let (mut altura, mut mas_alta, mut mas_baja) = (0.0_f32, 0.0_f32, 0.0_f32);
        loop {
            altura += ejecucion.velocidad_vertical().unwrap_or(0.0) * CUADRO;
            mas_alta = mas_alta.max(altura);
            mas_baja = mas_baja.min(altura);
            if !ejecucion.avanzar(CUADRO) {
                return (altura, mas_alta, mas_baja, ejecucion);
            }
        }
    }

    #[test]
    fn el_looping_sube_da_la_vuelta_y_vuelve_a_su_altura() {
        let (final_, mas_alta, mas_baja, ejecucion) = recorrer(Maniobra::Looping);
        assert!(final_.abs() < 0.2);
        assert!(mas_alta > 8.5 && mas_baja > -0.1);
        assert!((ejecucion.cabeceo() - TAU).abs() < 1e-4);
    }

    #[test]
    fn el_picado_baja_en_u_y_vuelve_con_el_morro_recto() {
        let (final_, mas_alta, mas_baja, ejecucion) = recorrer(Maniobra::Picado);
        assert!(final_.abs() < 0.2);
        assert!(mas_baja < -6.5 && mas_alta < 0.1);
        assert!(ejecucion.cabeceo().abs() < 1e-3);
    }

    #[test]
    fn el_tirabuzon_da_una_vuelta_entera_hacia_su_lado() {
        let (final_, _, _, ejecucion) = recorrer(Maniobra::desde_toque(Toque::Derecha));
        assert_eq!(final_, 0.0);
        assert!((ejecucion.alabeo() + TAU).abs() < 1e-4);
        assert_eq!(
            Maniobra::desde_toque(Toque::Izquierda),
            Maniobra::Tirabuzon { sentido: -1.0 }
        );
    }
}
