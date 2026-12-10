use glam::{Mat4, Vec3};

use super::chispas::Chispas;
use super::estela::Estela;
use super::sucesos::Suceso;
use crate::utilidades::{Azar, factor_de_suavizado};

const RAPIDEZ_DE_CALMA: f32 = 3.5;
const CHISPAS_POR_GOLPE: usize = 10;
const CHISPAS_POR_DERRAPE: usize = 3;
const DURACION_DE_LA_LLUVIA: f32 = 9.0;
const SEMILLAS_POR_SEGUNDO: f32 = 45.0;
const ZONA_DE_LLUVIA_MINIMA: Vec3 = Vec3::new(-55.0, 26.0, -170.0);
const ZONA_DE_LLUVIA_MAXIMA: Vec3 = Vec3::new(55.0, 44.0, -15.0);
const CAIDA_DE_SEMILLA: Vec3 = Vec3::new(0.0, -4.0, 0.0);
const DURACION_DE_SEMILLA: f32 = 2.6;
const TAMANIO_DE_SEMILLA: f32 = 0.9;
const SEMILLA_DE_CHISPAS: u32 = 77;
const SEMILLA_DE_LLUVIA: u32 = 1234;

pub struct Efectos {
    chispas: Chispas,
    semillas: Chispas,
    estela: Estela,
    azar: Azar,
    lluvia_restante: f32,
    semillas_pendientes: f32,
    destello: f32,
}

impl Efectos {
    pub fn nuevos() -> Self {
        Self {
            chispas: Chispas::nuevas(SEMILLA_DE_CHISPAS),
            semillas: Chispas::nuevas(SEMILLA_DE_LLUVIA),
            estela: Estela::default(),
            azar: Azar::nuevo(SEMILLA_DE_LLUVIA),
            lluvia_restante: 0.0,
            semillas_pendientes: 0.0,
            destello: 0.0,
        }
    }

    pub fn estallar_por(&mut self, suceso: Suceso, lugar: Vec3) {
        let (cantidad, fuerza) = match suceso {
            Suceso::CascoBlindado => (2, 6.0),
            Suceso::ImpactoEnSilo => (5, 9.0),
            Suceso::ImpactoEnJefe => (5, 12.0),
            Suceso::SiloRoto | Suceso::FumigadorDerribado => (40, 28.0),
            Suceso::PuntoDebilRoto => (140, 45.0),
            Suceso::JefeDerribado => (220, 45.0),
            Suceso::CosechadoraVencida => (300, 65.0),
            _ => (22, 20.0),
        };
        self.chispas.estallar(lugar, cantidad, fuerza);
        if suceso == Suceso::CosechadoraVencida {
            self.lluvia_restante = DURACION_DE_LA_LLUVIA;
        }
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.chispas.ajustar_densidad(densidad);
        self.semillas.ajustar_densidad(densidad);
    }

    pub fn golpear_a_la_nave(&mut self, lugar: Vec3) {
        self.destello = 1.0;
        self.chispas.estallar(lugar, CHISPAS_POR_GOLPE, 12.0);
    }

    pub fn avivar_estela(&mut self, nave: Option<Vec3>, velocidad_de_avance: f32, delta: f32) {
        self.estela.actualizar(nave, velocidad_de_avance, delta);
    }

    pub fn estela(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.estela.tramos()
    }

    pub fn chispear(&mut self, lugar: Vec3) {
        self.chispas.estallar(lugar, CHISPAS_POR_DERRAPE, 7.0);
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        self.destello -= self.destello * factor_de_suavizado(RAPIDEZ_DE_CALMA, delta);
        self.chispas.actualizar(velocidad_de_avance, delta);
        self.semillas.actualizar(velocidad_de_avance, delta);
        if self.lluvia_restante > 0.0 {
            self.lluvia_restante -= delta;
            self.semillas_pendientes += SEMILLAS_POR_SEGUNDO * delta;
        }
        while self.semillas_pendientes >= 1.0 {
            self.semillas_pendientes -= 1.0;
            let lugar = Vec3::new(
                self.azar
                    .entre(ZONA_DE_LLUVIA_MINIMA.x, ZONA_DE_LLUVIA_MAXIMA.x),
                self.azar
                    .entre(ZONA_DE_LLUVIA_MINIMA.y, ZONA_DE_LLUVIA_MAXIMA.y),
                self.azar
                    .entre(ZONA_DE_LLUVIA_MINIMA.z, ZONA_DE_LLUVIA_MAXIMA.z),
            );
            self.semillas.soltar(
                lugar,
                CAIDA_DE_SEMILLA,
                DURACION_DE_SEMILLA,
                TAMANIO_DE_SEMILLA,
            );
        }
    }

    pub fn destello(&self) -> f32 {
        self.destello
    }

    pub fn chispas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.chispas.transformaciones()
    }

    pub fn semillas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.semillas.transformaciones()
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DURACION_DE_LA_LLUVIA, Efectos};
    use crate::juego::sucesos::Suceso;
    use glam::Vec3;

    #[test]
    fn vencer_a_la_cosechadora_hace_llover_semillas_un_rato() {
        let mut efectos = Efectos::nuevos();
        efectos.actualizar(70.0, 0.5);
        assert_eq!(efectos.semillas().count(), 0);
        efectos.estallar_por(Suceso::CosechadoraVencida, Vec3::ZERO);
        efectos.actualizar(70.0, 0.5);
        assert!(efectos.semillas().count() > 10);
        for _ in 0..((DURACION_DE_LA_LLUVIA + 4.0) * 30.0) as u32 {
            efectos.actualizar(70.0, 1.0 / 30.0);
        }
        assert_eq!(efectos.semillas().count(), 0);
    }

    #[test]
    fn el_destello_del_golpe_se_apaga() {
        let mut efectos = Efectos::nuevos();
        efectos.golpear_a_la_nave(Vec3::ZERO);
        assert_eq!(efectos.destello(), 1.0);
        efectos.actualizar(70.0, 5.0);
        assert!(efectos.destello() < 0.01);
    }
}
