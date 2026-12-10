use super::terraza::{Cultivo, terraza};
use super::{anillo, espantapajaros, fumigador};
use crate::motor::{Almacen, IdModelo};

const SEMILLA_DEL_TRIGO: u32 = 311;
const SEMILLA_DEL_HUERTO: u32 = 977;

#[derive(Clone, Copy)]
pub struct ModelosDelEscenario {
    pub anillo_de_riego: IdModelo,
    pub terraza_de_trigo: IdModelo,
    pub terraza_de_huerto: IdModelo,
    pub espantapajaros: IdModelo,
    pub fumigador: IdModelo,
}

impl ModelosDelEscenario {
    pub fn crear(almacen: &mut Almacen) -> Self {
        Self {
            anillo_de_riego: almacen.crear_malla(&anillo::anillo_de_riego()),
            terraza_de_trigo: almacen.crear_malla(&terraza(Cultivo::Trigo, SEMILLA_DEL_TRIGO)),
            terraza_de_huerto: almacen.crear_malla(&terraza(Cultivo::Huerto, SEMILLA_DEL_HUERTO)),
            espantapajaros: almacen.crear_malla(&espantapajaros::espantapajaros()),
            fumigador: almacen.crear_malla(&fumigador::fumigador()),
        }
    }
}
