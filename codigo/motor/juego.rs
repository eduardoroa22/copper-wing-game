use super::{Almacen, Altavoz, Calidad, Entrada, Escena};
use crate::utilidades::Resultado;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Sigue,
    Termina,
    PantallaCompleta(bool),
    Calidad(Option<Calidad>),
}

pub trait Juego: Sized {
    fn crear(almacen: &mut Almacen) -> Resultado<Self>;
    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) -> Estado;
    fn componer(&self, escena: &mut Escena);
    fn aplicar_calidad(&mut self, _calidad: Calidad) {}
}
