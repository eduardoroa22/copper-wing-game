use std::f32::consts::{PI, TAU};

use glam::Vec2;

use super::doble_toque::Toque;

const DURACION_DEL_TIRABUZON: f32 = 0.45;
const DURACION_DEL_LOOPING: f32 = 1.1;
const DURACION_DEL_PICADO: f32 = 0.9;
const DURACION_DEL_SACACORCHOS: f32 = 0.8;
const DURACION_DEL_DESVIO: f32 = 0.4;
const VUELTAS_DEL_SACACORCHOS: f32 = 2.0;
const ANCHO_DEL_SACACORCHOS: f32 = 14.0;
const RADIO_DE_LA_HELICE: f32 = 2.4;
const PASO_DE_LA_DERIVADA: f32 = 0.002;
const ALTURA_DEL_LOOPING: f32 = 9.0;
const HONDURA_DEL_PICADO: f32 = 7.0;
const RETROCESO_DEL_LOOPING: f32 = 1.5;
const CABECEO_DEL_PICADO: f32 = 0.9;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Maniobra {
    Tirabuzon { sentido: f32 },
    Sacacorchos { sentido: f32 },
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
            Self::Sacacorchos { .. } => DURACION_DEL_SACACORCHOS,
            Self::Looping => DURACION_DEL_LOOPING,
            Self::Picado => DURACION_DEL_PICADO,
        }
    }

    fn desnivel(self) -> f32 {
        match self {
            Self::Tirabuzon { .. } | Self::Sacacorchos { .. } => 0.0,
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

    pub fn velocidad_en_helice(&self) -> Option<Vec2> {
        let Maniobra::Sacacorchos { sentido } = self.maniobra else {
            return None;
        };
        let avance = self.avance();
        let desde = (avance - PASO_DE_LA_DERIVADA).max(0.0);
        let hasta = (avance + PASO_DE_LA_DERIVADA).min(1.0);
        let recorrido = lugar_en_la_helice(hasta, sentido) - lugar_en_la_helice(desde, sentido);
        Some(recorrido / ((hasta - desde) * DURACION_DEL_SACACORCHOS))
    }

    pub fn desvia_los_tiros(&self) -> bool {
        matches!(self.maniobra, Maniobra::Sacacorchos { .. }) && self.tiempo < DURACION_DEL_DESVIO
    }

    pub fn cabeceo(&self) -> f32 {
        match self.maniobra {
            Maniobra::Tirabuzon { .. } | Maniobra::Sacacorchos { .. } => 0.0,
            Maniobra::Looping => self.fase(),
            Maniobra::Picado => -CABECEO_DEL_PICADO * self.fase().sin(),
        }
    }

    pub fn alabeo(&self) -> f32 {
        match self.maniobra {
            Maniobra::Tirabuzon { sentido } => -sentido * TAU * suavizar(self.avance()),
            Maniobra::Sacacorchos { sentido } => {
                -sentido * TAU * VUELTAS_DEL_SACACORCHOS * suavizar(self.avance())
            }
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

fn lugar_en_la_helice(avance: f32, sentido: f32) -> Vec2 {
    let angulo = PI * 0.5 - sentido * TAU * VUELTAS_DEL_SACACORCHOS * avance;
    let radio = RADIO_DE_LA_HELICE * (avance * PI).sin();
    Vec2::X * sentido * ANCHO_DEL_SACACORCHOS * suavizar(avance) + Vec2::from_angle(angulo) * radio
}

fn suavizar(avance: f32) -> f32 {
    0.5 - 0.5 * (avance * PI).cos()
}

#[cfg(test)]
mod pruebas {
    use std::f32::consts::TAU;

    use glam::Vec2;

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
    fn el_sacacorchos_avanza_de_lado_en_helice_y_desvia_solo_al_principio() {
        for sentido in [-1.0, 1.0] {
            let mut ejecucion = Ejecucion::nueva(Maniobra::Sacacorchos { sentido });
            let (mut lugar, mut mas_alto, mut mas_bajo) = (Vec2::ZERO, 0.0_f32, 0.0_f32);
            let mut desviando = 0.0;
            loop {
                lugar += ejecucion.velocidad_en_helice().unwrap_or(Vec2::ZERO) * CUADRO;
                mas_alto = mas_alto.max(lugar.y);
                mas_bajo = mas_bajo.min(lugar.y);
                if ejecucion.desvia_los_tiros() {
                    desviando += CUADRO;
                }
                if !ejecucion.avanzar(CUADRO) {
                    break;
                }
            }
            assert!((lugar.x - sentido * 14.0).abs() < 0.5 && lugar.y.abs() < 0.5);
            assert!(mas_alto > 1.5 && mas_bajo < -1.5);
            assert!((desviando - 0.4_f32).abs() < 0.02);
            assert!((ejecucion.alabeo() + sentido * TAU * 2.0).abs() < 1e-3);
        }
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
