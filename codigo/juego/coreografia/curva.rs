use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tramo {
    pub puntos: [Vec3; 4],
    pub duracion: f32,
    pub es_peligroso: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Muestra {
    pub posicion: Vec3,
    pub velocidad: Vec3,
    pub es_peligroso: bool,
}

impl Tramo {
    pub fn nuevo(puntos: [Vec3; 4], duracion: f32) -> Self {
        Self {
            puntos,
            duracion: duracion.max(0.05),
            es_peligroso: false,
        }
    }

    pub fn peligroso(self) -> Self {
        Self {
            es_peligroso: true,
            ..self
        }
    }

    pub fn punto(&self, avance: f32) -> Vec3 {
        let [a, b, c, d] = self.puntos;
        let u = avance.clamp(0.0, 1.0);
        let resto = 1.0 - u;
        a * (resto * resto * resto)
            + b * (3.0 * resto * resto * u)
            + c * (3.0 * resto * u * u)
            + d * (u * u * u)
    }

    pub fn velocidad(&self, avance: f32) -> Vec3 {
        let [a, b, c, d] = self.puntos;
        let u = avance.clamp(0.0, 1.0);
        let resto = 1.0 - u;
        let derivada =
            (b - a) * (3.0 * resto * resto) + (c - b) * (6.0 * resto * u) + (d - c) * (3.0 * u * u);
        derivada / self.duracion
    }
}

#[derive(Clone, Debug, Default)]
pub struct Recorrido {
    tramos: Vec<Tramo>,
}

impl Recorrido {
    pub fn nuevo(tramos: Vec<Tramo>) -> Self {
        Self { tramos }
    }

    pub fn final_(&self) -> Option<Vec3> {
        self.tramos.last().map(|tramo| tramo.puntos[3])
    }

    pub fn muestra(&self, tiempo: f32) -> Option<Muestra> {
        let mut restante = tiempo.max(0.0);
        for tramo in &self.tramos {
            if restante <= tramo.duracion {
                let avance = restante / tramo.duracion;
                return Some(Muestra {
                    posicion: tramo.punto(avance),
                    velocidad: tramo.velocidad(avance),
                    es_peligroso: tramo.es_peligroso,
                });
            }
            restante -= tramo.duracion;
        }
        None
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Recorrido, Tramo};
    use glam::Vec3;

    #[test]
    fn el_tramo_empieza_y_acaba_en_sus_extremos() {
        let tramo = Tramo::nuevo(
            [
                Vec3::ZERO,
                Vec3::X,
                Vec3::new(2.0, 1.0, 0.0),
                Vec3::new(3.0, 1.0, 0.0),
            ],
            2.0,
        );
        assert_eq!(tramo.punto(0.0), Vec3::ZERO);
        assert_eq!(tramo.punto(1.0), Vec3::new(3.0, 1.0, 0.0));
        assert!(tramo.velocidad(0.0).abs_diff_eq(Vec3::X * 1.5, 1e-5));
    }

    #[test]
    fn el_recorrido_encadena_tramos_y_termina() {
        let ida = Tramo::nuevo([Vec3::ZERO, Vec3::X, Vec3::X * 2.0, Vec3::X * 3.0], 1.0);
        let vuelta = Tramo::nuevo([Vec3::X * 3.0, Vec3::X * 2.0, Vec3::X, Vec3::ZERO], 1.0);
        let recorrido = Recorrido::nuevo(vec![ida, vuelta.peligroso()]);
        let mitad = recorrido.muestra(1.5).map(|muestra| muestra.es_peligroso);
        assert_eq!(mitad, Some(true));
        assert!(recorrido.muestra(2.1).is_none());
        assert_eq!(recorrido.final_(), Some(Vec3::ZERO));
    }
}
