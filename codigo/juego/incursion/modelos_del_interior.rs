use glam::Mat4;

use super::malla_del_engranaje::engranaje_gigante;
use super::mallas_de_sabotaje::{eje_del_engranaje, hoja_de_compuerta, rodillo_de_puas};
use super::mallas_del_conducto::{
    maquinaria, panel_con_franja, panel_con_lamparas, panel_con_tuberia, panel_liso,
};
use crate::juego::modelos::Modelos;
use crate::motor::{Almacen, Escena, IdModelo, Resalte, Resplandor};
use crate::utilidades::Resultado;

const COLOR_DEL_RIEL: [u8; 3] = [255, 176, 40];

#[derive(Clone, Copy)]
pub struct ModelosDelInterior {
    pub panel_liso: IdModelo,
    pub panel_con_franja: IdModelo,
    pub panel_con_lamparas: IdModelo,
    pub panel_con_tuberia: IdModelo,
    pub maquinaria: IdModelo,
    pub hoja: IdModelo,
    pub rodillo: IdModelo,
    pub riel: IdModelo,
    pub engranaje: IdModelo,
    pub eje: IdModelo,
    pub regulador: IdModelo,
}

impl ModelosDelInterior {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            panel_liso: almacen.crear_malla(&panel_liso()),
            panel_con_franja: almacen.crear_malla(&panel_con_franja()),
            panel_con_lamparas: almacen.crear_malla(&panel_con_lamparas()),
            panel_con_tuberia: almacen.crear_malla(&panel_con_tuberia()),
            maquinaria: almacen.crear_malla(&maquinaria()),
            hoja: almacen.crear_malla(&hoja_de_compuerta()),
            rodillo: almacen.crear_malla(&rodillo_de_puas()),
            riel: almacen.crear_caja_luminosa(COLOR_DEL_RIEL),
            engranaje: almacen.crear_malla(&engranaje_gigante()),
            eje: almacen.crear_malla(&eje_del_engranaje()),
            regulador: almacen.cargar_modelo("regulador_de_carga.glb")?,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parte {
    PanelLiso,
    PanelConFranja,
    PanelConLamparas,
    PanelConTuberia,
    Maquinaria,
    Hoja,
    Rodillo,
    Riel,
    Engranaje,
    Eje,
    Regulador,
    Rombo,
    Segador,
    Tallo,
    Nudo,
    Follaje,
    Haz,
    Baliza,
    Marco,
    Soporte,
    Semilla,
}

pub trait Lienzo {
    fn poner(&mut self, parte: Parte, forma: Mat4, resalte: Resalte);
    fn brillar(&mut self, resplandor: Resplandor);
}

pub struct LienzoDeEscena<'a> {
    pub escena: &'a mut Escena,
    pub modelos: &'a Modelos,
}

impl LienzoDeEscena<'_> {
    fn modelo_de(&self, parte: Parte) -> IdModelo {
        let interior = &self.modelos.interior;
        match parte {
            Parte::PanelLiso => interior.panel_liso,
            Parte::PanelConFranja => interior.panel_con_franja,
            Parte::PanelConLamparas => interior.panel_con_lamparas,
            Parte::PanelConTuberia => interior.panel_con_tuberia,
            Parte::Maquinaria => interior.maquinaria,
            Parte::Hoja => interior.hoja,
            Parte::Rodillo => interior.rodillo,
            Parte::Riel => interior.riel,
            Parte::Engranaje => interior.engranaje,
            Parte::Eje => interior.eje,
            Parte::Regulador => interior.regulador,
            Parte::Rombo => self.modelos.punto_debil,
            Parte::Segador => self.modelos.segador,
            Parte::Tallo => self.modelos.enredaderas.tallo,
            Parte::Nudo => self.modelos.enredaderas.nudo,
            Parte::Follaje => self.modelos.enredaderas.hoja,
            Parte::Haz => self.modelos.semilla,
            Parte::Baliza => self.modelos.luz_de_emergencia,
            Parte::Marco => self.modelos.acero_del_conducto,
            Parte::Soporte => self.modelos.costilla_del_conducto,
            Parte::Semilla => self.modelos.semilla_dorada,
        }
    }
}

impl Lienzo for LienzoDeEscena<'_> {
    fn poner(&mut self, parte: Parte, forma: Mat4, resalte: Resalte) {
        let modelo = self.modelo_de(parte);
        self.escena.agregar_resaltado(modelo, forma, resalte);
    }

    fn brillar(&mut self, resplandor: Resplandor) {
        self.escena.agregar_resplandor(resplandor);
    }
}
