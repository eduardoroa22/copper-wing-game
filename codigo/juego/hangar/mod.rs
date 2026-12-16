mod aeronave;
mod ficha;
mod fichas;
mod granero;
mod modelos_de_aeronaves;
mod pantalla;
#[cfg(test)]
mod pruebas;
mod rotulos;
mod vista_de_la_nave;

pub use aeronave::Aeronave;
pub use ficha::{Ficha, Lanzadera, Motor, Planta};
pub use granero::Granero;
pub use modelos_de_aeronaves::ModelosDeAeronaves;
pub use pantalla::{Hangar, Salida, empieza_en_el_hangar, hangar_de_depuracion};
pub use vista_de_la_nave::{Figura, componer_la_aeronave};
