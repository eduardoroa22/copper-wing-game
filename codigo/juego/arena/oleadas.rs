use std::f32::consts::PI;

use glam::{Quat, Vec3};

use super::direccion::{Arena, Fase};
use super::marco::Marco;
use super::trillador::Trillador;
use crate::juego::sucesos::Suceso;

const DISTANCIA_DE_LAS_OLEADAS: f32 = 390.0;
const ALTURA_DE_LAS_OLEADAS: f32 = 14.0;
const ALTURA_DEL_JEFE: f32 = 22.0;
const ESPERA_ENTRE_OLEADAS: f32 = 3.0;
const ESPERA_DEL_JEFE: f32 = 2.0;
const REZAGADOS_ADMITIDOS: usize = 1;
const DESCANSO_AL_DESPEJAR: f32 = 3.0;
const OLEADAS: [&[(usize, f32)]; 2] = [&[(5, 0.0)], &[(4, 0.4 * PI), (4, -0.4 * PI)]];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turno {
    Oleada(usize),
    Jefe,
    Despejado,
    Asedio,
    Sitiada,
}

impl Arena {
    pub(super) fn combatir(&mut self, delta: f32, marco: &Marco, sucesos: &mut Vec<Suceso>) {
        self.espera -= delta;
        match self.turno {
            Turno::Oleada(_) if self.espera > 0.0 || !self.quedan_pocos() => {}
            Turno::Oleada(numero) => match OLEADAS.get(numero) {
                Some(oleada) => {
                    self.lanzar_la_oleada(marco, oleada);
                    self.turno = Turno::Oleada(numero + 1);
                    self.espera = if numero + 1 < OLEADAS.len() {
                        ESPERA_ENTRE_OLEADAS
                    } else {
                        ESPERA_DEL_JEFE
                    };
                }
                None => {
                    self.llamar_al_trillador(marco);
                    self.turno = Turno::Jefe;
                    sucesos.push(Suceso::JefeAparece);
                }
            },
            Turno::Jefe => {
                if self.jefe.is_none() {
                    self.turno = Turno::Despejado;
                    self.espera = DESCANSO_AL_DESPEJAR;
                }
            }
            Turno::Despejado if self.espera <= 0.0 => {
                self.pasar_a(Fase::Alineacion);
                sucesos.push(Suceso::ArenaDespejada);
            }
            Turno::Despejado | Turno::Asedio | Turno::Sitiada => {}
        }
    }

    fn quedan_pocos(&self) -> bool {
        self.cazadores.cuantos() <= REZAGADOS_ADMITIDOS
    }

    fn llamar_al_trillador(&mut self, marco: &Marco) {
        let hacia = Quat::from_rotation_y(marco.guiniada) * Vec3::NEG_Z;
        let lugar = (marco.lugar + hacia * DISTANCIA_DE_LAS_OLEADAS).with_y(ALTURA_DEL_JEFE);
        self.jefe = Some(Trillador::llegando_a(lugar, marco.lugar));
    }

    fn lanzar_la_oleada(&mut self, marco: &Marco, oleada: &[(usize, f32)]) {
        for (cantidad, angulo) in oleada {
            let hacia = Quat::from_rotation_y(marco.guiniada + angulo) * Vec3::NEG_Z;
            let centro = marco.lugar
                + hacia * DISTANCIA_DE_LAS_OLEADAS
                + Vec3::Y * self.azar.entre(0.0, ALTURA_DE_LAS_OLEADAS);
            self.cazadores
                .soltar_escuadra(centro, marco.lugar, *cantidad, &mut self.azar);
        }
    }
}
