use super::anillo;
use super::arrozal::ModelosDelArrozal;
use super::drenadora::ModelosDeLaDrenadora;
use super::esclusas::ModelosDeLasEsclusas;
use super::materiales::LAMINA_DE_MATERIALES;
use super::modulo_de_silo::{VARIANTES, modulo_de_silo};
use crate::motor::{Almacen, IdModelo};
use crate::utilidades::Resultado;

#[derive(Clone, Copy)]
pub struct ModelosDelEscenario {
    pub anillo_de_riego: IdModelo,
    pub terraza_flotante: IdModelo,
    pub espantapajaros: IdModelo,
    pub fumigador: IdModelo,
    pub modulos_de_silo: [IdModelo; VARIANTES],
    pub arrozal: ModelosDelArrozal,
    pub esclusas: ModelosDeLasEsclusas,
    pub drenadora: ModelosDeLaDrenadora,
}

impl ModelosDelEscenario {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            anillo_de_riego: almacen.crear_malla(&anillo::anillo_de_riego()),
            terraza_flotante: almacen.cargar_modelo("terraza_flotante.glb")?,
            espantapajaros: almacen.cargar_modelo("espantapajaros.glb")?,
            fumigador: almacen.cargar_modelo("fumigador.glb")?,
            modulos_de_silo: std::array::from_fn(|variante| {
                almacen.crear_malla_revestida(&modulo_de_silo(variante), LAMINA_DE_MATERIALES)
            }),
            arrozal: ModelosDelArrozal::cargar(almacen),
            esclusas: ModelosDeLasEsclusas::cargar(almacen),
            drenadora: ModelosDeLaDrenadora::cargar(almacen),
        })
    }
}
