#[derive(Default)]
pub struct Orilla {
    recorrido_hasta_la_boca: Option<f32>,
}

impl Orilla {
    pub fn cerrar_en(&mut self, recorrido: f32) {
        self.recorrido_hasta_la_boca = Some(recorrido);
    }

    pub fn sigue_el_campo(&self) -> bool {
        self.recorrido_hasta_la_boca.is_none()
    }

    pub fn muestra(&self, lejania: f32, avance: f32) -> bool {
        self.recorrido_hasta_la_boca
            .is_none_or(|boca| avance - lejania < boca)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Orilla;

    #[test]
    fn el_campo_se_ve_solo_hasta_la_boca_de_las_esclusas() {
        let mut orilla = Orilla::default();
        assert!(orilla.sigue_el_campo() && orilla.muestra(-600.0, 900.0));
        orilla.cerrar_en(1_000.0);
        assert!(!orilla.sigue_el_campo());
        assert!(orilla.muestra(-50.0, 900.0));
        assert!(!orilla.muestra(-150.0, 900.0));
    }
}
