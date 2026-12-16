mod anillo;
mod arrozal;
mod barro;
mod drenadora;
mod esclusas;
mod espantapajaros;
mod fumigador;
pub mod materiales;
mod modelos_del_escenario;
mod modulo_de_silo;
mod nenufares;
mod paleta;
mod roca_de_la_terraza;
mod terraza_flotante;

pub use anillo::{GROSOR_DEL_ANILLO, RADIO_DEL_ANILLO};
pub use espantapajaros::{
    ALTURA_DE_LA_CABEZA, RADIO_DE_LA_CABEZA, baliza_del_espantapajaros, boca_del_espantapajaros,
    forma_del_espantapajaros,
};
pub use fumigador::{
    RADIO_DEL_FUMIGADOR, boquillas_del_fumigador, faro_del_fumigador, forma_del_fumigador,
};
pub use modelos_del_escenario::ModelosDelEscenario;
pub use modulo_de_silo::variante_del_modulo;
pub use roca_de_la_terraza::salida_de_la_terraza;
pub use terraza_flotante::forma_de_la_terraza;
