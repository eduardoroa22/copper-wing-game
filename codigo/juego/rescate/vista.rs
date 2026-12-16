use std::f32::consts::PI;

use glam::{Mat4, Quat, Vec3};

use super::{Estado, PRIMER_GOLPE, Rescate};
use crate::juego::enjambre::CUERPO_DEL_SEGADOR;
use crate::motor::Resplandor;

const RITMO_DEL_TIRO: f32 = 2.6;
const COLOR_DEL_TIRO: [f32; 4] = [1.6, 0.2, 0.08, 0.6];
const COLOR_DEL_HUMO: [f32; 4] = [0.1, 0.09, 0.09, 0.45];
const BOCANADAS: usize = 7;

impl Rescate {
    pub fn segadores(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.perseguidores.iter().map(|perseguidor| {
            Mat4::from_scale_rotation_translation(
                Vec3::splat(CUERPO_DEL_SEGADOR.tamanio),
                Quat::from_rotation_y(PI) * Quat::from_rotation_z(self.inclinacion),
                perseguidor.lugar,
            )
        })
    }

    pub fn brillos(&self) -> Vec<Resplandor> {
        let mut brillos = Vec::new();
        if self.esta_en_curso() && self.tiempo > PRIMER_GOLPE {
            for (indice, perseguidor) in self.perseguidores.iter().enumerate() {
                let avance = (self.tiempo * RITMO_DEL_TIRO + indice as f32 * 0.37).fract();
                let camino = self.lugar - perseguidor.lugar;
                brillos.push(
                    Resplandor::redondo(perseguidor.lugar + camino * avance, 0.7, COLOR_DEL_TIRO)
                        .alargado(camino.normalize_or(Vec3::NEG_Z) * 2.2),
                );
            }
        }
        let danio = 1.0 - self.casco;
        if self.estado != Estado::Ausente && danio > 0.35 {
            for bocanada in 0..BOCANADAS {
                let edad = (self.tiempo * 1.4 + bocanada as f32 / BOCANADAS as f32).fract();
                let lugar = self.lugar + Vec3::new(0.0, 1.5 + edad * 2.0, 3.0 + edad * 16.0);
                brillos.push(
                    Resplandor::redondo(lugar, 1.0 + 2.6 * edad, COLOR_DEL_HUMO)
                        .atenuado((1.0 - edad) * danio),
                );
            }
        }
        brillos
    }
}
