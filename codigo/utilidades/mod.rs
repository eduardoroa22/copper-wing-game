mod azar;
mod geometria;
mod imagen;
mod matematica;
mod resultado;

pub use azar::Azar;
pub use geometria::{girar_hacia, punto_mas_cercano_del_segmento};
pub use imagen::{ImagenColor, cadena_de_reducciones};
pub use matematica::{avance_entre, factor_de_suavizado};
pub use resultado::Resultado;
