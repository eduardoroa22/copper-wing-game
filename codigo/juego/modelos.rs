use super::escenario::ModelosDelEscenario;
use super::piezas::Pieza;
use crate::motor::{Almacen, IdModelo};
use crate::utilidades::Resultado;

const COLOR_DEL_LASER: [u8; 3] = [40, 255, 225];
const COLOR_DE_LA_ESTELA: [u8; 3] = [30, 170, 160];
const COLOR_DE_CHISPA: [u8; 3] = [255, 175, 60];
const COLOR_DE_SEMILLA: [u8; 3] = [255, 215, 70];
const COLOR_DE_PUNTO_DEBIL: [u8; 3] = [255, 240, 120];
const COLOR_DE_ENREDADERA: [u8; 3] = [70, 215, 90];
const COLOR_DE_PANEL_CLARO: [u8; 3] = [176, 104, 62];
const COLOR_DE_PANEL_OSCURO: [u8; 3] = [70, 78, 74];
const COLOR_DE_LUZ_DE_RIEGO: [u8; 3] = [60, 230, 210];
const COLOR_DE_NUBE: [u8; 3] = [176, 182, 140];

#[derive(Clone, Copy)]
pub struct Modelos {
    pub nave: IdModelo,
    pub ro: IdModelo,
    pub brujula: IdModelo,
    pub silo: IdModelo,
    pub cosechadora: IdModelo,
    pub segador: IdModelo,
    pub trillador: IdModelo,
    pub bidon: IdModelo,
    pub semilla_dorada: IdModelo,
    pub laser: IdModelo,
    pub estela: IdModelo,
    pub chispa: IdModelo,
    pub semilla: IdModelo,
    pub punto_debil: IdModelo,
    pub enredadera: IdModelo,
    pub panel_claro: IdModelo,
    pub panel_oscuro: IdModelo,
    pub luz_de_riego: IdModelo,
    pub escenario: ModelosDelEscenario,
    nube: IdModelo,
}

impl Modelos {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: almacen.cargar_modelo("nave_cobre.glb")?,
            ro: almacen.cargar_modelo("ro_piloto.glb")?,
            brujula: almacen.cargar_modelo("brujula.glb")?,
            silo: almacen.cargar_modelo("silo_flotante.glb")?,
            cosechadora: almacen.cargar_modelo("cosechadora.glb")?,
            segador: almacen.cargar_modelo("segador.glb")?,
            trillador: almacen.cargar_modelo("trillador.glb")?,
            bidon: almacen.cargar_modelo("bidon_combustible.glb")?,
            semilla_dorada: almacen.cargar_modelo("semilla_dorada.glb")?,
            laser: almacen.crear_caja_luminosa(COLOR_DEL_LASER),
            estela: almacen.crear_caja_luminosa(COLOR_DE_LA_ESTELA),
            chispa: almacen.crear_caja_luminosa(COLOR_DE_CHISPA),
            semilla: almacen.crear_caja_luminosa(COLOR_DE_SEMILLA),
            punto_debil: almacen.crear_caja_luminosa(COLOR_DE_PUNTO_DEBIL),
            enredadera: almacen.crear_caja_luminosa(COLOR_DE_ENREDADERA),
            panel_claro: almacen.crear_caja(COLOR_DE_PANEL_CLARO),
            panel_oscuro: almacen.crear_caja(COLOR_DE_PANEL_OSCURO),
            luz_de_riego: almacen.crear_caja_luminosa(COLOR_DE_LUZ_DE_RIEGO),
            escenario: ModelosDelEscenario::cargar(almacen)?,
            nube: almacen.crear_caja(COLOR_DE_NUBE),
        })
    }

    pub fn de_pieza(&self, pieza: Pieza) -> IdModelo {
        match pieza {
            Pieza::Nube => self.nube,
            Pieza::TerrazaFlotante => self.escenario.terraza_flotante,
            Pieza::Espantapajaros => self.escenario.espantapajaros,
            Pieza::Fumigador => self.escenario.fumigador,
        }
    }
}
