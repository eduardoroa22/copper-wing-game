use crate::motor::{Almacen, IdModelo};
use crate::utilidades::Resultado;

const COLOR_DEL_LASER: [u8; 3] = [40, 255, 225];
const COLOR_DEL_TIRO_ENEMIGO: [u8; 3] = [255, 45, 25];
const COLOR_DE_CHISPA: [u8; 3] = [255, 175, 60];
const COLOR_DE_SEMILLA: [u8; 3] = [255, 215, 70];
const COLOR_DE_PUNTO_DEBIL: [u8; 3] = [255, 240, 120];
const COLOR_DE_ENREDADERA: [u8; 3] = [70, 215, 90];
const COLOR_DE_PANEL_CLARO: [u8; 3] = [176, 104, 62];
const COLOR_DE_PANEL_OSCURO: [u8; 3] = [70, 78, 74];
const COLOR_DE_LUZ_DE_RIEGO: [u8; 3] = [60, 230, 210];

#[derive(Clone, Copy)]
pub struct Modelos {
    pub nave: IdModelo,
    pub silo: IdModelo,
    pub cosechadora: IdModelo,
    pub segador: IdModelo,
    pub trillador: IdModelo,
    pub bidon: IdModelo,
    pub laser: IdModelo,
    pub tiro_enemigo: IdModelo,
    pub chispa: IdModelo,
    pub semilla: IdModelo,
    pub punto_debil: IdModelo,
    pub enredadera: IdModelo,
    pub panel_claro: IdModelo,
    pub panel_oscuro: IdModelo,
    pub luz_de_riego: IdModelo,
}

impl Modelos {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: almacen.cargar_modelo("nave_cobre.glb")?,
            silo: almacen.cargar_modelo("silo_flotante.glb")?,
            cosechadora: almacen.cargar_modelo("cosechadora.glb")?,
            segador: almacen.cargar_modelo("segador.glb")?,
            trillador: almacen.cargar_modelo("trillador.glb")?,
            bidon: almacen.cargar_modelo("bidon_combustible.glb")?,
            laser: almacen.crear_caja_luminosa(COLOR_DEL_LASER),
            tiro_enemigo: almacen.crear_caja_luminosa(COLOR_DEL_TIRO_ENEMIGO),
            chispa: almacen.crear_caja_luminosa(COLOR_DE_CHISPA),
            semilla: almacen.crear_caja_luminosa(COLOR_DE_SEMILLA),
            punto_debil: almacen.crear_caja_luminosa(COLOR_DE_PUNTO_DEBIL),
            enredadera: almacen.crear_caja_luminosa(COLOR_DE_ENREDADERA),
            panel_claro: almacen.crear_caja(COLOR_DE_PANEL_CLARO),
            panel_oscuro: almacen.crear_caja(COLOR_DE_PANEL_OSCURO),
            luz_de_riego: almacen.crear_caja_luminosa(COLOR_DE_LUZ_DE_RIEGO),
        })
    }
}
