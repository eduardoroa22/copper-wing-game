use glam::{Mat4, Vec2, Vec3};

use super::{Amenazas, Blanco};
use crate::juego::cosechadora::Etapa;
use crate::juego::piezas::Piezas;
use crate::motor::Resplandor;

const GROSOR_DE_LA_SENIAL: f32 = 0.5;
const TAMANIO_DE_LA_SENIAL: f32 = 0.55;
const GIRO_DE_LA_SENIAL: f32 = 2.5;

impl Amenazas {
    pub fn etapa_de_la_cosechadora(&self) -> Etapa {
        self.cosechadora.etapa()
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.fumigadores
            .humo()
            .chain(self.flota.humo())
            .chain(self.flotantes.brillos())
    }

    pub fn piezas(&self) -> Piezas {
        let mut piezas = Piezas::new();
        self.cultivos.agregar_piezas(&mut piezas);
        self.fumigadores.agregar_piezas(&mut piezas);
        self.flota.agregar_piezas(&mut piezas);
        self.minas.agregar_piezas(&mut piezas);
        self.flotantes.agregar_piezas(&mut piezas);
        piezas
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.cultivos
            .balizas()
            .chain(self.fumigadores.balizas())
            .chain(self.flota.balizas())
            .chain(self.minas.balizas())
    }

    pub fn resplandores_de_la_cosechadora(&self, centro_de_camara: Vec2) -> Vec<Resplandor> {
        self.cosechadora.resplandores(centro_de_camara)
    }

    pub fn blancos(&self) -> Vec<Blanco> {
        self.enjambre
            .blancos()
            .chain(self.cultivos.blancos(self.avance))
            .chain(self.fumigadores.blancos())
            .chain(self.flota.blancos())
            .chain(self.minas.blancos(self.avance))
            .chain(self.flotantes.blancos())
            .collect()
    }

    #[cfg(test)]
    pub fn peligros(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.flota.peligros()
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        self.enjambre
            .aviso_trasero()
            .or_else(|| self.flota.aviso_trasero())
    }

    #[cfg(test)]
    pub fn fumigadores(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fumigadores.posiciones()
    }

    #[cfg(test)]
    pub fn espantapajaros(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.cultivos.cabezas()
    }

    #[cfg(test)]
    pub fn blancos_de_la_flota(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.flota.blancos().map(|blanco| blanco.centro)
    }

    #[cfg(test)]
    pub fn blancos_flotantes(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.flotantes.blancos().map(|blanco| blanco.centro)
    }

    #[cfg(test)]
    pub fn lugares_de_las_minas(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.minas.lugares()
    }

    pub fn se_ve_la_cosechadora(&self) -> bool {
        self.cosechadora.esta_a_la_vista()
    }

    pub fn aviso_de_fumigador(&self) -> Option<(f32, f32)> {
        self.fumigadores.aviso()
    }

    pub fn segadores(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.enjambre.transformaciones()
    }

    pub fn cosechadora(&self, centro_de_camara: Vec2) -> Mat4 {
        self.cosechadora.transformacion(centro_de_camara)
    }

    pub fn lejania_de_la_cosechadora(&self) -> f32 {
        self.cosechadora.lejania()
    }

    pub fn seniales_de_puntos_debiles(&self) -> impl Iterator<Item = Mat4> {
        let giro = self.cosechadora.tiempo_en_etapa() * GIRO_DE_LA_SENIAL;
        let debiles: Vec<(Vec3, f32)> = self.flota.puntos_debiles().collect();
        debiles.into_iter().map(move |(lugar, radio)| {
            let lado = radio * TAMANIO_DE_LA_SENIAL * (1.0 + 0.15 * (giro * 2.0).sin());
            Mat4::from_translation(lugar + Vec3::Z * 2.0)
                * Mat4::from_rotation_z(giro)
                * Mat4::from_scale(Vec3::new(lado, lado, GROSOR_DE_LA_SENIAL))
        })
    }
}
