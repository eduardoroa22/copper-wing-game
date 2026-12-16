mod ataques;
mod casco;
mod conducta;
#[cfg(test)]
mod pruebas;
mod vista;

pub use casco::{CENTRO_DEL_CERCO, RADIO_DEL_ASEDIO, esta_dentro_del_casco, resbalar_por_el_casco};
pub use conducta::Nodriza;
pub use vista::FormasDeLaNodriza;
