mod actitud;
mod curva;
mod formaciones;
mod holgura;
mod maniobras;
mod perfil;
#[cfg(test)]
mod pruebas;
mod vuelo;

pub use actitud::Actitud;
pub use formaciones::{DE_FRENTE, EN_FILA, EN_HELICE, EN_TIJERA, EN_V, Formacion};
pub use holgura::DISTANCIA_MINIMA_DE_PASADA;
pub use maniobras::{Cruce, Lado, Maniobra, cruzar, pasar_de_largo, soltar_hacia};
pub use perfil::{AVISO_PREVIO, Perfil, ensanche_de, puesto_suelto};
pub use vuelo::{Cuerpo, Estilo, Guion, Vuelo};

#[cfg(test)]
pub use holgura::distancia_a_la_caja;
