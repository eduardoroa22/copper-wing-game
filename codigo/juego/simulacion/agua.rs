use super::Simulacion;
use crate::juego::arrozal::Arrozal;

impl Simulacion {
    pub(super) fn inundar(&mut self) {
        self.arrozal = Some(Arrozal::default());
        self.silos.vaciar();
        self.amenazas.esconder_la_cosechadora();
    }

    pub(super) fn rozar_el_agua(&mut self, delta: f32) {
        let velocidad_de_avance = self.velocidad_de_avance();
        let Some(arrozal) = &mut self.arrozal else {
            return;
        };
        arrozal.actualizar(
            &mut self.nave,
            velocidad_de_avance,
            delta,
            &mut self.sucesos,
        );
        self.arsenal
            .laseres()
            .retirar_si(|punto| arrozal.tragar_el_tiro(punto));
        self.tiros_enemigos
            .retirar_si(|punto| arrozal.tragar_el_tiro(punto));
    }
}
