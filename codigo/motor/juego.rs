use super::{Almacen, Altavoz, Entrada, Escena};
use crate::utilidades::Resultado;

pub trait Juego: Sized {
    fn crear(almacen: &mut Almacen) -> Resultado<Self>;
    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32);
    fn componer(&self, escena: &mut Escena);
}
