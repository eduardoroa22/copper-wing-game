use crate::motor::{Almacen, IdModelo};
use crate::utilidades::Resultado;

const COLOR_DEL_LASER: [u8; 3] = [40, 255, 225];
const COLOR_DEL_TIRO_ENEMIGO: [u8; 3] = [255, 45, 25];
const COLOR_DE_CHISPA: [u8; 3] = [255, 175, 60];

pub struct Modelos {
    pub nave: IdModelo,
    pub silo: IdModelo,
    pub cosechadora: IdModelo,
    pub segador: IdModelo,
    pub trillador: IdModelo,
    pub laser: IdModelo,
    pub tiro_enemigo: IdModelo,
    pub chispa: IdModelo,
}

impl Modelos {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: almacen.cargar_modelo("nave_cobre.glb")?,
            silo: almacen.cargar_modelo("silo_flotante.glb")?,
            cosechadora: almacen.cargar_modelo("cosechadora.glb")?,
            segador: almacen.cargar_modelo("segador.glb")?,
            trillador: almacen.cargar_modelo("trillador.glb")?,
            laser: almacen.crear_caja_luminosa(COLOR_DEL_LASER),
            tiro_enemigo: almacen.crear_caja_luminosa(COLOR_DEL_TIRO_ENEMIGO),
            chispa: almacen.crear_caja_luminosa(COLOR_DE_CHISPA),
        })
    }
}
