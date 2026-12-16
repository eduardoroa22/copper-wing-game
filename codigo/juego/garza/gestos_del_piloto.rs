use crate::motor::{Actuacion, Movimiento};

const DURACION_DEL_CAMBIO: f32 = 0.4;
const COMIENZO_DEL_SALUDO: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GestoDelPiloto {
    Conducir,
    Hablar,
    Despedirse,
}

impl GestoDelPiloto {
    fn movimiento(self) -> &'static str {
        match self {
            Self::Conducir => "conducir",
            Self::Hablar => "hablar",
            Self::Despedirse => "despedirse",
        }
    }

    fn comienzo(self) -> f32 {
        match self {
            Self::Despedirse => COMIENZO_DEL_SALUDO,
            Self::Conducir | Self::Hablar => 0.0,
        }
    }

    fn desde(self, instante: f32) -> Movimiento {
        Movimiento {
            nombre: self.movimiento(),
            instante: self.comienzo() + instante,
        }
    }
}

pub struct GestosDelPiloto {
    actual: (GestoDelPiloto, f32),
    previo: Option<(GestoDelPiloto, f32)>,
}

impl Default for GestosDelPiloto {
    fn default() -> Self {
        Self {
            actual: (GestoDelPiloto::Conducir, 0.0),
            previo: None,
        }
    }
}

impl GestosDelPiloto {
    pub fn actualizar(&mut self, gesto: GestoDelPiloto, delta: f32) {
        if gesto != self.actual.0 {
            self.previo = Some(self.actual);
            self.actual = (gesto, 0.0);
        }
        self.actual.1 += delta;
        if let Some((_, reloj)) = &mut self.previo {
            *reloj += delta;
        }
        if self.actual.1 >= DURACION_DEL_CAMBIO {
            self.previo = None;
        }
    }

    pub fn actuacion(&self) -> Actuacion {
        let (gesto, reloj) = self.actual;
        let actual = gesto.desde(reloj);
        match self.previo {
            Some((previo, reloj_previo)) => {
                let avance = (reloj / DURACION_DEL_CAMBIO).clamp(0.0, 1.0);
                let suave = avance * avance * (3.0 - 2.0 * avance);
                Actuacion::de(previo.desde(reloj_previo)).hacia(actual, suave)
            }
            None => Actuacion::de(actual),
        }
    }
}
