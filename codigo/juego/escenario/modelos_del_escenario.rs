use super::anillo;
use crate::motor::{Almacen, IdModelo};
use crate::utilidades::Resultado;

#[derive(Clone, Copy)]
pub struct ModelosDelEscenario {
    pub anillo_de_riego: IdModelo,
    pub terraza_flotante: IdModelo,
    pub espantapajaros: IdModelo,
    pub fumigador: IdModelo,
}

impl ModelosDelEscenario {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            anillo_de_riego: almacen.crear_malla(&anillo::anillo_de_riego()),
            terraza_flotante: almacen.cargar_modelo("terraza_flotante.glb")?,
            espantapajaros: almacen.cargar_modelo("espantapajaros.glb")?,
            fumigador: almacen.cargar_modelo("fumigador.glb")?,
        })
    }
}
