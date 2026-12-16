use super::Simulacion;
use crate::juego::arrozal::Arrozal;
use crate::juego::sucesos::Suceso;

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
        let mut entro_un_tiro = false;
        self.arsenal.laseres().retirar_si(|punto| {
            let entra = arrozal.tragar_el_tiro(punto);
            entro_un_tiro |= entra;
            entra
        });
        if entro_un_tiro && arrozal.anunciar_el_tiro() {
            self.sucesos.push(Suceso::TiroEnElAgua);
        }
        self.tiros_enemigos
            .retirar_si(|punto| arrozal.tragar_el_tiro(punto));
    }
}
