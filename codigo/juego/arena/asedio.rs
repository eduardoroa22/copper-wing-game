use glam::{Mat4, Vec3};

use super::direccion::{Arena, Fase};
use super::nodriza::{FormasDeLaNodriza, Nodriza};
use super::oleadas::Turno;
use super::presa::Presa;
use crate::juego::amenazas::Baja;
use crate::juego::sucesos::Suceso;
use crate::motor::Resplandor;

const GIRO_DE_LA_SENIAL: f32 = 2.5;
const TAMANIO_DE_LA_SENIAL: f32 = 0.45;
const GROSOR_DE_LA_SENIAL: f32 = 0.5;
const SALIENTE_DE_LA_SENIAL: f32 = 6.0;

impl Arena {
    pub fn ante_la_nodriza() -> Self {
        Self::con_nodriza(Nodriza::default())
    }

    pub fn ante_el_tambor() -> Self {
        Self::con_nodriza(Nodriza::con_el_tambor_al_descubierto())
    }

    pub fn con_la_boca_abierta() -> Self {
        Self::con_nodriza(Nodriza::con_la_boca_abierta())
    }

    pub fn hay_asedio(&self) -> bool {
        self.nodriza.is_some()
    }

    pub(super) fn asediar(&mut self, presa: &mut Presa, delta: f32, sucesos: &mut Vec<Suceso>) {
        let Some(nodriza) = &mut self.nodriza else {
            return;
        };
        nodriza.actualizar(presa, &mut self.cazadores, &mut self.azar, delta, sucesos);
    }

    pub(super) fn dirigir_el_asedio(&mut self, sucesos: &mut Vec<Suceso>) {
        if self.turno == Turno::Asedio {
            self.turno = Turno::Sitiada;
            sucesos.push(Suceso::CosechadoraLlega);
        }
        let abierta = self.nodriza.as_ref().is_some_and(Nodriza::abrio_la_boca);
        if abierta {
            if !sucesos.contains(&Suceso::BocaAbierta) {
                sucesos.push(Suceso::BocaAbierta);
            }
            self.pilotaje.levantar_muro(|lugar| lugar);
            self.pasar_a(Fase::Alineacion);
        }
    }

    pub(super) fn golpear_a_la_nodriza(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let suceso = self.nodriza.as_mut()?.recibir_disparo(punto, radio)?;
        Some(Baja {
            lugar: punto,
            suceso,
        })
    }

    pub fn vida_de_la_nodriza(&self) -> f32 {
        self.nodriza.as_ref().map_or(0.0, Nodriza::vida_restante)
    }

    pub fn formas_de_la_nodriza(&self) -> Option<FormasDeLaNodriza> {
        let marco = self.pilotaje.marco();
        self.nodriza.as_ref().map(|nodriza| nodriza.formas(marco))
    }

    pub fn brillos_de_la_nodriza(&self) -> Vec<Resplandor> {
        let marco = self.pilotaje.marco();
        self.nodriza
            .as_ref()
            .map(|nodriza| nodriza.brillos(marco, self.densidad))
            .unwrap_or_default()
    }

    pub fn seniales_de_la_nodriza(&self) -> Vec<Mat4> {
        let marco = self.pilotaje.marco();
        let giro = self.tiempo * GIRO_DE_LA_SENIAL;
        let debiles = self.nodriza.iter().flat_map(Nodriza::puntos_debiles);
        debiles
            .map(|debil| {
                let lado = debil.radio * TAMANIO_DE_LA_SENIAL * (1.0 + 0.15 * (giro * 2.0).sin());
                let lugar = marco.a_la_nave(debil.lugar + Vec3::Z * SALIENTE_DE_LA_SENIAL);
                Mat4::from_translation(lugar)
                    * Mat4::from_quat(marco.giro().inverse())
                    * Mat4::from_rotation_z(giro)
                    * Mat4::from_scale(Vec3::new(lado, lado, GROSOR_DE_LA_SENIAL))
            })
            .collect()
    }
}
