use glam::Vec3;

use super::bagre::Bagre;
use super::laguna::Laguna;
use super::{Arrozal, NIVEL_DEL_AGUA};
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::esclusas::Esclusas;

const ALTURA_A_RAS: f32 = 4.5;
const ORILLA_DE_LA_LAGUNA: f32 = 620.0;
const ALTURA_EN_LAS_ESCLUSAS: f32 = -4.0;

impl Arrozal {
    pub fn nivel(&self) -> f32 {
        self.caudal.nivel()
    }

    pub fn altura_de_la_hilera(&self) -> f32 {
        match self.esclusas {
            Some(_) => ALTURA_EN_LAS_ESCLUSAS,
            None => NIVEL_DEL_AGUA + ALTURA_A_RAS,
        }
    }

    pub fn crecida(&self) -> f32 {
        self.nivel() - NIVEL_DEL_AGUA
    }

    pub fn esclusas(&self) -> Option<&Esclusas> {
        self.esclusas.as_ref()
    }

    pub fn achicar(&mut self, metros: f32) {
        if self.esclusas.is_none() && self.laguna.is_none() {
            self.caudal.fijar_meta(NIVEL_DEL_AGUA - metros);
        }
    }

    pub fn acercar_las_esclusas(&mut self) {
        self.levantar(Esclusas::a_lo_lejos());
    }

    pub fn entrar_en_las_esclusas(&mut self) {
        self.postes.arrancar();
        self.levantar(Esclusas::ya_dentro());
        self.caudal.llenar_hasta(NIVEL_DEL_AGUA);
    }

    #[cfg(test)]
    pub fn postes(&self) -> impl Iterator<Item = glam::Vec2> + '_ {
        self.postes.puestos()
    }

    pub fn soltar_el_bagre(&mut self, columna: f32) {
        self.bagre = Some(Bagre::bajo(columna));
    }

    pub fn abrir_la_laguna(&mut self, ya_dentro: bool) {
        let orilla = if ya_dentro { 0.0 } else { ORILLA_DE_LA_LAGUNA };
        self.postes.arrancar();
        self.orilla.cerrar_en(self.avance);
        self.laguna = Some(Laguna::desde(self.avance + orilla));
        self.esclusas = None;
    }

    pub fn beber(&mut self, metros: f32, prisa: f32) {
        if self.laguna.is_some() {
            self.caudal.apurar(prisa);
            self.caudal.fijar_meta(NIVEL_DEL_AGUA - metros);
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        self.esclusas.as_mut()?.recibir_disparo(punto, radio)
    }

    pub fn blancos(&self, avance: f32) -> Vec<Blanco> {
        self.esclusas()
            .map(|esclusas| esclusas.blancos(avance).collect())
            .unwrap_or_default()
    }

    pub(super) fn mover_el_caudal(&mut self, velocidad_de_avance: f32, delta: f32) {
        if let Some(esclusas) = &mut self.esclusas {
            esclusas.actualizar(velocidad_de_avance, delta);
            self.caudal.fijar_meta(esclusas.nivel_del_agua());
        }
        self.caudal.actualizar(delta);
        if let Some(bagre) = &mut self.bagre {
            bagre.actualizar(delta);
        }
        self.bagre = self.bagre.take().filter(|bagre| !bagre.se_fue());
        let nivel = self.nivel();
        self.espuma.actualizar(nivel, velocidad_de_avance, delta);
    }

    fn levantar(&mut self, esclusas: Esclusas) {
        self.orilla.cerrar_en(self.avance - esclusas.boca());
        self.esclusas = Some(esclusas);
    }
}
