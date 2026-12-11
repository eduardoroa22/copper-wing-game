use glam::{Mat4, Quat, Vec3};

#[derive(Clone, Copy)]
pub struct Postura {
    pub traslacion: Vec3,
    pub giro: Quat,
    pub escala: Vec3,
}

impl Postura {
    pub fn matriz(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.escala, self.giro, self.traslacion)
    }

    pub fn mezclar(&self, otra: &Self, avance: f32) -> Self {
        Self {
            traslacion: self.traslacion.lerp(otra.traslacion, avance),
            giro: self.giro.slerp(otra.giro, avance),
            escala: self.escala.lerp(otra.escala, avance),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movimiento {
    pub nombre: &'static str,
    pub instante: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Actuacion {
    pub base: Movimiento,
    pub siguiente: Option<(Movimiento, f32)>,
}

impl Actuacion {
    pub fn de(base: Movimiento) -> Self {
        Self {
            base,
            siguiente: None,
        }
    }

    pub fn hacia(self, siguiente: Movimiento, avance: f32) -> Self {
        Self {
            siguiente: Some((siguiente, avance.clamp(0.0, 1.0))),
            ..self
        }
    }
}

#[derive(Clone)]
pub struct Curva<T> {
    pub tiempos: Vec<f32>,
    pub valores: Vec<T>,
    pub escalonada: bool,
}

impl<T: Copy> Curva<T> {
    pub fn en(&self, instante: f32, mezclar: impl Fn(T, T, f32) -> T) -> Option<T> {
        let siguiente = self.tiempos.partition_point(|tiempo| *tiempo <= instante);
        let anterior = siguiente.saturating_sub(1);
        let desde = *self.valores.get(anterior)?;
        let Some(hasta) = self.valores.get(siguiente).copied() else {
            return Some(desde);
        };
        if self.escalonada || siguiente == anterior {
            return Some(desde);
        }
        let (inicio, fin) = (self.tiempos[anterior], self.tiempos[siguiente]);
        let avance = (instante - inicio) / (fin - inicio).max(f32::EPSILON);
        Some(mezclar(desde, hasta, avance))
    }
}

#[derive(Clone, Default)]
pub struct Pista {
    pub traslacion: Option<Curva<Vec3>>,
    pub giro: Option<Curva<Quat>>,
    pub escala: Option<Curva<Vec3>>,
}

impl Pista {
    fn postura(&self, instante: f32, reposo: &Postura) -> Postura {
        let vector = |curva: &Option<Curva<Vec3>>| {
            curva.as_ref().and_then(|curva| {
                curva.en(instante, |desde, hasta, avance| desde.lerp(hasta, avance))
            })
        };
        let giro = self.giro.as_ref().and_then(|curva| {
            curva.en(instante, |desde, hasta, avance| desde.slerp(hasta, avance))
        });
        Postura {
            traslacion: vector(&self.traslacion).unwrap_or(reposo.traslacion),
            giro: giro.unwrap_or(reposo.giro),
            escala: vector(&self.escala).unwrap_or(reposo.escala),
        }
    }
}

#[derive(Clone)]
pub struct Clip {
    pub nombre: String,
    pub inicio: f32,
    pub fin: f32,
    pub pistas: Vec<Pista>,
}

impl Clip {
    pub fn postura(&self, hueso: usize, instante: f32, reposo: &Postura) -> Postura {
        let duracion = (self.fin - self.inicio).max(f32::EPSILON);
        let dentro = self.inicio + instante.rem_euclid(duracion);
        self.pistas
            .get(hueso)
            .map_or(*reposo, |pista| pista.postura(dentro, reposo))
    }
}

#[cfg(test)]
mod pruebas {
    use super::Curva;

    fn mezcla(desde: f32, hasta: f32, avance: f32) -> f32 {
        desde + (hasta - desde) * avance
    }

    fn curva(escalonada: bool) -> Curva<f32> {
        Curva {
            tiempos: vec![1.0, 2.0, 4.0],
            valores: vec![10.0, 20.0, 40.0],
            escalonada,
        }
    }

    #[test]
    fn la_curva_interpola_y_se_queda_en_los_extremos() {
        let curva = curva(false);
        assert_eq!(curva.en(0.0, mezcla), Some(10.0));
        assert_eq!(curva.en(1.5, mezcla), Some(15.0));
        assert_eq!(curva.en(3.0, mezcla), Some(30.0));
        assert_eq!(curva.en(9.0, mezcla), Some(40.0));
    }

    #[test]
    fn la_curva_escalonada_no_interpola() {
        assert_eq!(curva(true).en(3.9, mezcla), Some(20.0));
    }

    #[test]
    fn una_curva_vacia_no_da_valor() {
        let vacia = Curva::<f32> {
            tiempos: Vec::new(),
            valores: Vec::new(),
            escalonada: false,
        };
        assert_eq!(vacia.en(1.0, mezcla), None);
    }
}
