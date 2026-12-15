use glam::{Vec2, Vec3};

use super::formaciones::{Formacion, Puesto};
use super::holgura::DISTANCIA_MINIMA_DE_PASADA;
use super::maniobras::{Adelantamiento, Lado, adelantar_y_volver};
use super::vuelo::{Cuerpo, Guion};
use crate::utilidades::Azar;

pub const AVISO_PREVIO: f32 = 1.1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Perfil {
    pub cuerpo: Cuerpo,
    pub rapidez: f32,
    pub entrada: (f32, f32),
    pub giro: (f32, f32),
    pub ataque: (f32, f32),
    pub dispersion: Vec2,
    pub zona: Vec2,
    pub margen: f32,
}

pub fn ensanche_de(formacion: &Formacion) -> f32 {
    formacion
        .puestos
        .iter()
        .map(|puesto| puesto.desplazamiento.truncate().length())
        .fold(0.0, f32::max)
}

impl Perfil {
    pub fn holgura(&self, lado: Lado, ensanche: f32) -> f32 {
        let eje = lado.direccion().abs();
        DISTANCIA_MINIMA_DE_PASADA + eje.dot(self.cuerpo.medio.truncate()) + self.margen + ensanche
    }

    pub fn adelantamiento(
        &self,
        lado: Lado,
        ancla: Vec2,
        ensanche: f32,
        azar: &mut Azar,
    ) -> Adelantamiento {
        let desvio = Vec2::new(
            azar.entre(-self.dispersion.x, self.dispersion.x),
            azar.entre(-self.dispersion.y, self.dispersion.y),
        );
        let destino = (ancla + desvio).clamp(-self.zona, self.zona);
        Adelantamiento {
            lado,
            entrada: azar.entre(self.entrada.0, self.entrada.1),
            giro: -azar.entre(self.giro.0, self.giro.1),
            holgura: self.holgura(lado, ensanche),
            rapidez: self.rapidez,
            ataque: (destino - ancla).extend(-azar.entre(self.ataque.0, self.ataque.1)),
        }
    }

    pub fn guion_desde_atras(
        &self,
        plan: &Adelantamiento,
        ancla: Vec2,
        formacion: Formacion,
        puesto: Puesto,
    ) -> Guion {
        Guion {
            recorrido: adelantar_y_volver(plan),
            ancla,
            puesto,
            formacion,
            lado: Some(plan.lado.direccion()),
            sale_al_terminar: false,
            espera: AVISO_PREVIO,
        }
    }
}

pub fn puesto_suelto(retraso: f32) -> Puesto {
    Puesto {
        desplazamiento: Vec3::ZERO,
        retraso,
    }
}
