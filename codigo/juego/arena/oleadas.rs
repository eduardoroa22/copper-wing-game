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
const DISTANCIA_A_LA_ESPALDA: f32 = 170.0;
const OLEADAS: [Oleada; 2] = [
    Oleada {
        escuadras: &[(4, 0.0)],
        acosadoras: 1,
        acorazadas: &[],
    },
    Oleada {
        escuadras: &[(4, 0.4 * PI)],
        acosadoras: 1,
        acorazadas: &[-0.3 * PI],
    },
];

struct Oleada {
    escuadras: &'static [(usize, f32)],
    acosadoras: usize,
    acorazadas: &'static [f32],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turno {
    Oleada(usize),
    Jefe,
    Despejado,
    Asedio,
    Sitiada,
}

impl Arena {
    pub fn ante_la_flotilla() -> Self {
        let mut arena = Self::en_la_entrada();
        let nave = arena.pilotaje.marco().lugar;
        arena
            .acorazadas
            .soltar(nave + Vec3::new(10.0, 6.0, -150.0), nave);
        arena
            .acosadoras
            .soltar(nave + Vec3::new(0.0, 6.0, DISTANCIA_A_LA_ESPALDA), nave);
        arena.turno = Turno::Oleada(1);
        arena
    }

    pub(super) fn combatir(&mut self, delta: f32, marco: &Marco, sucesos: &mut Vec<Suceso>) {
        self.espera -= delta;
        match self.turno {
            Turno::Oleada(_) if self.espera > 0.0 || !self.quedan_pocos() => {}
            Turno::Oleada(numero) => match OLEADAS.get(numero) {
                Some(oleada) => {
                    self.lanzar_la_oleada(marco, oleada, sucesos);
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
        let quedan =
            self.cazadores.cuantos() + self.acosadoras.cuantas() + self.acorazadas.cuantas();
        quedan <= REZAGADOS_ADMITIDOS
    }

    fn llamar_al_trillador(&mut self, marco: &Marco) {
        self.acosadoras.retirar();
        self.acorazadas.retirar();
        let hacia = Quat::from_rotation_y(marco.guiniada) * Vec3::NEG_Z;
        let lugar = (marco.lugar + hacia * DISTANCIA_DE_LAS_OLEADAS).with_y(ALTURA_DEL_JEFE);
        self.jefe = Some(Trillador::llegando_a(lugar, marco.lugar));
    }

    fn lanzar_la_oleada(&mut self, marco: &Marco, oleada: &Oleada, sucesos: &mut Vec<Suceso>) {
        for (cantidad, angulo) in oleada.escuadras {
            let centro = self.puesto_de_salida(marco, *angulo);
            self.cazadores
                .soltar_escuadra(centro, marco.lugar, *cantidad, &mut self.azar);
        }
        for angulo in oleada.acorazadas {
            let centro = self.puesto_de_salida(marco, *angulo);
            self.acorazadas.soltar(centro, marco.lugar);
            sucesos.push(Suceso::EmpacadoraLlega);
        }
        for puesto in 0..oleada.acosadoras {
            let lado = puesto as f32 * 14.0;
            let atras = marco.giro() * Vec3::new(lado, 6.0, DISTANCIA_A_LA_ESPALDA);
            self.acosadoras.soltar(marco.lugar + atras, marco.lugar);
            sucesos.push(Suceso::DesgranadoraALaCola);
        }
    }

    fn puesto_de_salida(&mut self, marco: &Marco, angulo: f32) -> Vec3 {
        let hacia = Quat::from_rotation_y(marco.guiniada + angulo) * Vec3::NEG_Z;
        marco.lugar
            + hacia * DISTANCIA_DE_LAS_OLEADAS
            + Vec3::Y * self.azar.entre(0.0, ALTURA_DE_LAS_OLEADAS)
    }
}
