use super::{Almacen, Altavoz, Entrada, Escena};
use crate::utilidades::Resultado;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Sigue,
    Termina,
    PantallaCompleta(bool),
}

pub trait Juego: Sized {
    fn crear(almacen: &mut Almacen) -> Resultado<Self>;
    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) -> Estado;
    fn componer(&self, escena: &mut Escena);
}
