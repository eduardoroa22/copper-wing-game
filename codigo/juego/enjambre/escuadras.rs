use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use super::{
    CUERPO_DEL_SEGADOR, ESTILO_DEL_SEGADOR, Enjambre, Escuadra, INTERVALO_DE_OLEADAS,
    PERFIL_DEL_SEGADOR, ZONA_DE_VUELO,
};
use crate::juego::coreografia::{
    EN_FILA, Guion, Lado, Maniobra, Vuelo, cruzar, ensanche_de, puesto_suelto, soltar_hacia,
};

const LADO_DE_LA_PARED: f32 = 32.0;
const PROFUNDIDAD_DEL_CRUCE: (f32, f32) = (30.0, 60.0);
const DURACION_DE_LA_SUELTA: f32 = 2.4;
const RETRASO_ENTRE_SUELTAS: f32 = 0.3;

impl Enjambre {
    pub fn lanzar_escuadra(&mut self, escuadra: Escuadra, objetivo: Vec2) {
        self.espera_de_oleada = self.espera_de_oleada.max(INTERVALO_DE_OLEADAS);
        let ancla = objetivo.clamp(-ZONA_DE_VUELO, ZONA_DE_VUELO);
        let formacion = escuadra.formacion;
        let guion_comun = match escuadra.maniobra {
            Maniobra::DesdeAtras {
                lado,
                junto_a_la_pared,
            } => {
                let (ancla, ensanche) = if junto_a_la_pared {
                    (lado_de_la_pared(lado, ancla), 0.0)
                } else {
                    (ancla, ensanche_de(&formacion))
                };
                let mut plan =
                    PERFIL_DEL_SEGADOR.adelantamiento(lado, ancla, ensanche, &mut self.azar);
                if junto_a_la_pared {
                    plan.holgura = 0.0;
                    plan.ataque = (Vec2::ZERO - ancla).extend(plan.ataque.z);
                }
                PERFIL_DEL_SEGADOR.guion_desde_atras(&plan, ancla, formacion, puesto_suelto(0.0))
            }
            Maniobra::Cruce(cruce) => {
                let profundidad = -self
                    .azar
                    .entre(PROFUNDIDAD_DEL_CRUCE.0, PROFUNDIDAD_DEL_CRUCE.1);
                Guion {
                    recorrido: cruzar(&cruce, profundidad),
                    ancla: ancla * 0.6,
                    puesto: puesto_suelto(0.0),
                    formacion,
                    lado: None,
                    sale_al_terminar: true,
                    espera: 0.0,
                }
            }
        };
        let fase = self.azar.entre(0.0, PI * 2.0);
        for puesto in formacion.puestos {
            let guion = Guion {
                puesto: *puesto,
                ..guion_comun.clone()
            };
            self.agregar(
                Vuelo::coreografiado(guion, fase, ESTILO_DEL_SEGADOR, CUERPO_DEL_SEGADOR),
                escuadra.armada,
            );
        }
    }

    pub fn soltar(&mut self, desde: Vec3, objetivo: Vec2, cantidad: usize, armados: bool) {
        for indice in 0..cantidad {
            let desvio = Vec2::new(self.azar.entre(-12.0, 12.0), self.azar.entre(-6.0, 6.0));
            let destino = (objetivo + desvio).clamp(-ZONA_DE_VUELO, ZONA_DE_VUELO);
            let profundidad = -self
                .azar
                .entre(PERFIL_DEL_SEGADOR.ataque.0, PERFIL_DEL_SEGADOR.ataque.1);
            let guion = Guion {
                recorrido: soltar_hacia(desde, destino.extend(profundidad), DURACION_DE_LA_SUELTA),
                ancla: Vec2::ZERO,
                puesto: puesto_suelto(indice as f32 * RETRASO_ENTRE_SUELTAS),
                formacion: EN_FILA,
                lado: None,
                sale_al_terminar: false,
                espera: 0.0,
            };
            let fase = self.azar.entre(0.0, PI * 2.0);
            self.agregar(
                Vuelo::coreografiado(guion, fase, ESTILO_DEL_SEGADOR, CUERPO_DEL_SEGADOR),
                armados,
            );
        }
    }
}

fn lado_de_la_pared(lado: Lado, ancla: Vec2) -> Vec2 {
    let direccion = lado.direccion();
    if direccion.x != 0.0 {
        Vec2::new(direccion.x * LADO_DE_LA_PARED, ancla.y * 0.5)
    } else {
        Vec2::new(ancla.x * 0.5, direccion.y * LADO_DE_LA_PARED * 0.6)
    }
}
