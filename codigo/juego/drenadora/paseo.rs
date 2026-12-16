use crate::utilidades::avance_entre;

pub const LEJANIA_DE_LA_MARCHA: f32 = -172.0;
const LEJANIA_DE_DETRAS: f32 = 105.0;
const DURACION_DE_LA_MARCHA: f32 = 9.5;
const DURACION_DEL_CRUCE: f32 = 5.2;
const DURACION_DE_DETRAS: f32 = 1.7;
const DURACION_DEL_ADELANTO: f32 = 3.8;
const MOMENTO_DE_LA_MARCA: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tramo {
    Marcha,
    Cruce,
    Detras,
    Adelanta,
}

pub struct Paseo {
    pub tramo: Tramo,
    reloj: f32,
}

impl Default for Paseo {
    fn default() -> Self {
        Self {
            tramo: Tramo::Marcha,
            reloj: 0.0,
        }
    }
}

impl Tramo {
    fn duracion(self) -> f32 {
        match self {
            Self::Marcha => DURACION_DE_LA_MARCHA,
            Self::Cruce => DURACION_DEL_CRUCE,
            Self::Detras => DURACION_DE_DETRAS,
            Self::Adelanta => DURACION_DEL_ADELANTO,
        }
    }

    fn siguiente(self) -> Self {
        match self {
            Self::Marcha => Self::Cruce,
            Self::Cruce => Self::Detras,
            Self::Detras => Self::Adelanta,
            Self::Adelanta => Self::Marcha,
        }
    }
}

impl Paseo {
    pub fn actualizar(&mut self, delta: f32) -> Option<Tramo> {
        self.reloj += delta;
        if self.reloj < self.tramo.duracion() {
            return None;
        }
        self.reloj = 0.0;
        self.tramo = self.tramo.siguiente();
        Some(self.tramo)
    }

    pub fn lejania(&self) -> f32 {
        let avance = avance_entre(self.reloj, 0.0, self.tramo.duracion());
        let entre = |desde: f32, hasta: f32| desde + (hasta - desde) * avance;
        match self.tramo {
            Tramo::Marcha => LEJANIA_DE_LA_MARCHA,
            Tramo::Cruce => entre(LEJANIA_DE_LA_MARCHA, LEJANIA_DE_DETRAS),
            Tramo::Detras => LEJANIA_DE_DETRAS,
            Tramo::Adelanta => entre(LEJANIA_DE_DETRAS, LEJANIA_DE_LA_MARCHA),
        }
    }

    pub fn toca_marcar(&self, delta: f32) -> bool {
        self.tramo == Tramo::Cruce
            && (self.reloj - delta..self.reloj).contains(&MOMENTO_DE_LA_MARCA)
    }

    pub fn avisa_por_detras(&self) -> bool {
        self.tramo == Tramo::Detras
    }
}
