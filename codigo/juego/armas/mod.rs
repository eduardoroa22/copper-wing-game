mod drones;
mod equipo;
mod lanzamisiles;
mod misiles;
#[cfg(test)]
mod pruebas;
mod rayo;
mod tipos;
mod vista;

pub use drones::RADIO_DEL_TIRO_DE_DRON;
pub use equipo::{Equipo, Mando};
pub use misiles::Reventon;
pub use rayo::ALCANCE_DEL_RAYO;
pub use tipos::{Pieza, TipoDeCanion, TipoDeMisil};
pub use vista::{componer_el_armamento, escribir_el_armamento};
