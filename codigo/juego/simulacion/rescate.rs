use super::Simulacion;
use crate::juego::sucesos::Suceso;

const SEMILLAS_POR_REPARACION: u32 = 7;

impl Simulacion {
    pub(super) fn hay_tregua(&self) -> bool {
        let hay_oleadas = self.nivel.hay_oleadas() && !self.rescate.esta_en_curso();
        !(hay_oleadas || self.incursion.pide_segadores())
    }

    pub(super) fn acompaniar_a_mateo(&mut self, delta: f32) {
        if self.sucesos.contains(&Suceso::MateoPideAyuda) {
            self.rescate.empezar();
        }
        if self.sucesos.contains(&Suceso::MateoGuia) {
            self.rescate.guiar();
        }
        self.rescate
            .actualizar(delta, self.nave.posicion(), &mut self.sucesos);
    }

    pub(super) fn contar_las_semillas(&mut self, sucesos: &[Suceso]) {
        for _ in sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::SemillaRecogida)
        {
            self.semillas_recogidas += 1;
            if self
                .semillas_recogidas
                .is_multiple_of(SEMILLAS_POR_REPARACION)
            {
                self.nave.curar();
            }
        }
    }
}
