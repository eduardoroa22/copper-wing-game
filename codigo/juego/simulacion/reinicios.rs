use super::Simulacion;
use crate::juego::arena::Arena;
use crate::juego::estadisticas::Estadisticas;
use crate::juego::nivel::{Itinerario, Nivel};
use crate::juego::puntaje::Puntaje;

impl Simulacion {
    pub fn volver_a_empezar(&mut self) {
        self.empezar_en(self.nivel.itinerario(), self.puntaje.mejor());
    }

    pub fn empezar_en(&mut self, itinerario: &'static dyn Itinerario, mejor: u32) {
        self.puntaje = Puntaje::con_mejor(mejor);
        self.estadisticas = Estadisticas::default();
        self.reiniciar_con(Nivel::de(itinerario, false), 0);
    }

    pub(super) fn reiniciar(&mut self) {
        let ante_el_jefe = self.arena.as_ref().is_some_and(Arena::llego_el_jefe);
        let nivel = self.nivel.repetir_desde(self.nivel.sector());
        self.reiniciar_con(nivel, self.puntos_del_sector);
        if ante_el_jefe {
            self.entrar_en(Arena::ante_el_trillador());
        }
    }

    fn reiniciar_con(&mut self, nivel: Nivel, puntos: u32) {
        let mut puntaje = std::mem::take(&mut self.puntaje);
        puntaje.volver_a(puntos);
        let estadisticas = self.estadisticas;
        let modo_de_disparo = self.modo_de_disparo;
        let presupuesto = self.presupuesto;
        let efectos_de_velocidad = self.efectos_de_velocidad;
        let sensibilidad = self.sensibilidad;
        *self = Self {
            puntaje,
            estadisticas,
            puntos_del_sector: puntos,
            efectos_de_velocidad,
            ..Self::empezar(nivel)
        };
        self.aplicar_presupuesto(presupuesto);
        self.fijar_sensibilidad(sensibilidad);
        self.fijar_modo_de_disparo(modo_de_disparo);
    }
}
