use glam::Vec3;

const VENTAJA_PARA_CAMBIAR: f32 = 0.65;
const SALTO_MAXIMO: f32 = 8.0;

#[derive(Default)]
pub struct Prioridad {
    lugar: Option<Vec3>,
}

impl Prioridad {
    pub fn actualizar(&mut self, candidatos: &[Vec3], nave: Vec3) {
        let cercano_a = |punto: Vec3| {
            candidatos
                .iter()
                .copied()
                .min_by(|uno, otro| uno.distance(punto).total_cmp(&otro.distance(punto)))
        };
        let actual = self.lugar.and_then(cercano_a).filter(|lugar| {
            self.lugar
                .is_some_and(|antes| antes.distance(*lugar) < SALTO_MAXIMO)
        });
        let cercano = cercano_a(nave);
        self.lugar = match (actual, cercano) {
            (Some(actual), Some(cercano))
                if cercano.distance(nave) > actual.distance(nave) * VENTAJA_PARA_CAMBIAR =>
            {
                Some(actual)
            }
            _ => cercano,
        };
    }

    pub fn lugar(&self) -> Option<Vec3> {
        self.lugar
    }
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::Prioridad;

    #[test]
    fn no_salta_entre_dos_blancos_parecidos_pero_si_a_uno_mucho_mas_cercano() {
        let mut prioridad = Prioridad::default();
        let primero = Vec3::X * 100.0;
        prioridad.actualizar(&[primero, Vec3::X * 130.0], Vec3::ZERO);
        prioridad.actualizar(&[primero, Vec3::NEG_X * 90.0], Vec3::ZERO);
        assert_eq!(prioridad.lugar(), Some(primero));
        prioridad.actualizar(&[primero, Vec3::NEG_X * 40.0], Vec3::ZERO);
        assert_eq!(prioridad.lugar(), Some(Vec3::NEG_X * 40.0));
        prioridad.actualizar(&[], Vec3::ZERO);
        assert_eq!(prioridad.lugar(), None);
    }
}
