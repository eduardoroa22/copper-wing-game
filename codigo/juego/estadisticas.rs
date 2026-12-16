use super::sucesos::Suceso;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Estadisticas {
    pub disparos: u32,
    pub aciertos: u32,
    pub derribos: u32,
    pub semillas: u32,
    pub combo_maximo: u32,
    pub mateo_a_salvo: bool,
    pub esclusas: u32,
}

impl Estadisticas {
    pub fn anotar(&mut self, sucesos: &[Suceso]) {
        for suceso in sucesos {
            match suceso {
                Suceso::MateoSalvado => self.mateo_a_salvo = true,
                Suceso::TiroCargado | Suceso::TiroDoble => self.disparos += 1,
                suceso if suceso.es_disparo() => self.disparos += 1,
                Suceso::SemillaRecogida => self.semillas += 1,
                Suceso::EsclusaAbierta => self.esclusas += 1,
                Suceso::Cosecha(cantidad) => self.combo_maximo = self.combo_maximo.max(*cantidad),
                suceso if suceso.es_derribo() => self.derribos += 1,
                _ => {}
            }
        }
    }

    pub fn acertar(&mut self) {
        self.aciertos += 1;
    }

    pub fn precision(&self) -> f32 {
        if self.disparos == 0 {
            return 0.0;
        }
        (self.aciertos as f32 / self.disparos as f32).min(1.0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Estadisticas;
    use crate::juego::sucesos::Suceso;

    #[test]
    fn cuenta_tiros_derribos_semillas_y_el_mejor_combo() {
        let mut estadisticas = Estadisticas::default();
        estadisticas.anotar(&[
            Suceso::Disparo,
            Suceso::Disparo,
            Suceso::TiroCargado,
            Suceso::SegadorDerribado,
            Suceso::SemillaRecogida,
            Suceso::Cosecha(4),
            Suceso::Cosecha(2),
            Suceso::ImpactoEnJefe,
        ]);
        estadisticas.acertar();
        assert_eq!(estadisticas.disparos, 3);
        assert_eq!(estadisticas.derribos, 1);
        assert_eq!(estadisticas.semillas, 1);
        assert_eq!(estadisticas.combo_maximo, 4);
        assert!((estadisticas.precision() - 1.0 / 3.0).abs() < 1e-5);
    }
}
