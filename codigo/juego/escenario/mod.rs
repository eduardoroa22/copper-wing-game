mod adornos;
mod anillo;
mod espantapajaros;
mod fumigador;
mod modelos_del_escenario;
mod paleta;
mod terraza;

#[cfg(test)]
pub use anillo::{GROSOR_DEL_ANILLO, RADIO_DEL_ANILLO};
pub use espantapajaros::{ALTURA_DE_LA_BALIZA, ALTURA_DE_LA_CABEZA, RADIO_DE_LA_CABEZA};
pub use modelos_del_escenario::ModelosDelEscenario;
pub use terraza::MEDIDAS_DE_LA_TERRAZA;
