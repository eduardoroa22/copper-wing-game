use glam::{Mat4, Vec3};

use super::direccion::Arena;
use super::trillador::{FormasDelTrillador, Trillador};
use crate::motor::Resplandor;

const GIRO_DE_LA_SENIAL: f32 = 2.5;
const LADO_DE_LA_SENIAL: f32 = 2.6;
const ALTURA_DE_LA_SENIAL: f32 = 8.0;
const GROSOR_DE_LA_SENIAL: f32 = 0.5;

impl Arena {
    pub fn trillador(&self) -> Option<&Trillador> {
        self.jefe.as_ref()
    }

    pub fn vida_del_jefe(&self) -> f32 {
        self.jefe.as_ref().map_or(0.0, Trillador::vida_restante)
    }

    pub fn formas_del_trillador(&self) -> Option<FormasDelTrillador> {
        let vista = self.pilotaje.marco().vista();
        let formas = self.jefe.as_ref()?.formas();
        Some(FormasDelTrillador {
            cuerpo: vista * formas.cuerpo,
            rodillo: vista * formas.rodillo,
            nucleo: vista * formas.nucleo,
        })
    }

    pub fn senial_del_nucleo(&self) -> Option<Mat4> {
        let lugar = self.jefe.as_ref()?.senial_del_nucleo()? + Vec3::Y * ALTURA_DE_LA_SENIAL;
        let giro = self.tiempo * GIRO_DE_LA_SENIAL;
        let lado = LADO_DE_LA_SENIAL * (1.0 + 0.15 * (giro * 2.0).sin());
        Some(
            Mat4::from_translation(self.pilotaje.marco().a_la_nave(lugar))
                * Mat4::from_rotation_z(giro)
                * Mat4::from_scale(Vec3::new(lado, lado, GROSOR_DE_LA_SENIAL)),
        )
    }

    pub fn brillos_del_trillador(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let marco = self.pilotaje.marco();
        self.jefe
            .iter()
            .flat_map(|jefe| jefe.brillos(self.densidad))
            .map(|brillo| Resplandor {
                centro: marco.a_la_nave(brillo.centro),
                ..brillo
            })
    }
}
