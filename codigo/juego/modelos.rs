use super::cosechadora::forma_del_tambor;
use super::enredaderas::ModelosDeEnredadera;
use super::escenario::ModelosDelEscenario;
use super::hangar::ModelosDeAeronaves;
use super::incursion::ModelosDelInterior;
use super::laminas::Laminas;
use super::lunas::ModelosDeLasLunas;
use super::modelos_de_enemigos::ModelosDeEnemigos;
use super::piezas::Pieza;
use glam::Mat4;

use crate::motor::{Almacen, Escena, IdModelo, Resalte};
use crate::utilidades::Resultado;

const COLOR_DE_CHISPA: [u8; 3] = [255, 175, 60];
const COLOR_DE_SEMILLA: [u8; 3] = [255, 215, 70];
const COLOR_DE_PUNTO_DEBIL: [u8; 3] = [255, 240, 120];
const COLOR_DE_LUZ_DE_RIEGO: [u8; 3] = [60, 230, 210];
const COLOR_DE_LUZ_APAGADA: [u8; 3] = [24, 78, 74];
const COLOR_DEL_ACERO_DEL_CONDUCTO: [u8; 3] = [30, 32, 38];
const COLOR_DE_LA_COSTILLA_DEL_CONDUCTO: [u8; 3] = [70, 44, 36];
const COLOR_DE_LA_LUZ_DE_EMERGENCIA: [u8; 3] = [120, 20, 14];
const COLOR_DE_LA_CHATARRA: [u8; 3] = [62, 58, 56];

#[derive(Clone, Copy)]
pub struct ModelosDelTrillador {
    pub cuerpo: IdModelo,
    pub rodillo: IdModelo,
    pub nucleo: IdModelo,
}

#[derive(Clone, Copy)]
pub struct Modelos {
    pub nave: IdModelo,
    pub aeronaves: ModelosDeAeronaves,
    pub ro: IdModelo,
    pub brujula: IdModelo,
    pub mateo: IdModelo,
    pub garza: IdModelo,
    pub helice: IdModelo,
    pub silo: IdModelo,
    pub cosechadora: IdModelo,
    pub tambor: IdModelo,
    pub segador: IdModelo,
    pub trillador: ModelosDelTrillador,
    pub bidon: IdModelo,
    pub semilla_dorada: IdModelo,
    pub chispa: IdModelo,
    pub semilla: IdModelo,
    pub punto_debil: IdModelo,
    pub enredaderas: ModelosDeEnredadera,
    pub luz_de_riego: IdModelo,
    pub luz_apagada: IdModelo,
    pub acero_del_conducto: IdModelo,
    pub costilla_del_conducto: IdModelo,
    pub luz_de_emergencia: IdModelo,
    pub chatarra: IdModelo,
    pub escenario: ModelosDelEscenario,
    pub interior: ModelosDelInterior,
    pub enemigos: ModelosDeEnemigos,
    pub laminas: Laminas,
    pub lunas: ModelosDeLasLunas,
}

impl Modelos {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        let nave = almacen.cargar_modelo("nave_cobre.glb")?;
        Ok(Self {
            nave,
            aeronaves: ModelosDeAeronaves::cargar(almacen, nave)?,
            ro: almacen.cargar_modelo("ro_piloto.glb")?,
            brujula: almacen.cargar_modelo("brujula.glb")?,
            mateo: almacen.cargar_modelo("mateo.glb")?,
            garza: almacen.cargar_modelo("nave_garza.glb")?,
            helice: almacen.cargar_modelo("helice_garza.glb")?,
            silo: almacen.cargar_modelo("silo_flotante.glb")?,
            cosechadora: almacen.cargar_modelo("cosechadora.glb")?,
            tambor: almacen.cargar_modelo("cosechadora_tambor.glb")?,
            segador: almacen.cargar_modelo("segador.glb")?,
            trillador: ModelosDelTrillador {
                cuerpo: almacen.cargar_modelo("trillador.glb")?,
                rodillo: almacen.cargar_modelo("trillador_rodillo.glb")?,
                nucleo: almacen.cargar_modelo("trillador_nucleo.glb")?,
            },
            bidon: almacen.cargar_modelo("bidon_combustible.glb")?,
            semilla_dorada: almacen.cargar_modelo("semilla_dorada.glb")?,
            chispa: almacen.crear_caja_luminosa(COLOR_DE_CHISPA),
            semilla: almacen.crear_caja_luminosa(COLOR_DE_SEMILLA),
            punto_debil: almacen.crear_caja_luminosa(COLOR_DE_PUNTO_DEBIL),
            enredaderas: ModelosDeEnredadera::cargar(almacen),
            luz_de_riego: almacen.crear_caja_luminosa(COLOR_DE_LUZ_DE_RIEGO),
            luz_apagada: almacen.crear_caja(COLOR_DE_LUZ_APAGADA),
            acero_del_conducto: almacen.crear_caja(COLOR_DEL_ACERO_DEL_CONDUCTO),
            costilla_del_conducto: almacen.crear_caja(COLOR_DE_LA_COSTILLA_DEL_CONDUCTO),
            luz_de_emergencia: almacen.crear_caja(COLOR_DE_LA_LUZ_DE_EMERGENCIA),
            chatarra: almacen.crear_caja(COLOR_DE_LA_CHATARRA),
            escenario: ModelosDelEscenario::cargar(almacen)?,
            interior: ModelosDelInterior::cargar(almacen)?,
            enemigos: ModelosDeEnemigos::cargar(almacen)?,
            laminas: Laminas::cargar(almacen),
            lunas: ModelosDeLasLunas::cargar(almacen),
        })
    }

    pub fn poner_la_cosechadora(&self, escena: &mut Escena, casco: Mat4, resalte: Resalte) {
        escena.agregar_resaltado(self.cosechadora, casco, resalte);
        escena.agregar_resaltado(self.tambor, forma_del_tambor(casco, 0.0), resalte);
    }

    pub fn de_pieza(&self, pieza: Pieza) -> IdModelo {
        match pieza {
            Pieza::TerrazaFlotante => self.escenario.terraza_flotante,
            Pieza::Espantapajaros => self.escenario.espantapajaros,
            Pieza::Fumigador => self.escenario.fumigador,
            Pieza::Desgranadora => self.enemigos.desgranadora.id,
            Pieza::Empacadora => self.enemigos.empacadora.id,
            Pieza::Tolva => self.enemigos.tolva.id,
            Pieza::Paca => self.enemigos.paca,
            Pieza::Escudo => self.enemigos.escudo,
            Pieza::Mina => self.enemigos.mina,
            Pieza::Tallo => self.enemigos.tallo,
            Pieza::Trasplantadora => self.enemigos.trasplantadora.id,
            Pieza::Achicadora => self.enemigos.achicadora.id,
        }
    }

    pub fn ajuste_de_pieza(&self, pieza: Pieza) -> Mat4 {
        match pieza {
            Pieza::Desgranadora => self.enemigos.desgranadora.ajuste,
            Pieza::Empacadora => self.enemigos.empacadora.ajuste,
            Pieza::Tolva => self.enemigos.tolva.ajuste,
            Pieza::Trasplantadora => self.enemigos.trasplantadora.ajuste,
            Pieza::Achicadora => self.enemigos.achicadora.ajuste,
            _ => Mat4::IDENTITY,
        }
    }
}
