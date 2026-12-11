use super::simulacion::Simulacion;
use super::sucesos::Suceso;
use crate::motor::Interfaz;

#[derive(Default)]
pub struct EstadoDeLaMira {}

impl EstadoDeLaMira {
    pub fn actualizar(&mut self, _sucesos: &[Suceso], _simulacion: &Simulacion, _delta: f32) {}

    pub fn anotar_en(&self, _interfaz: &mut Interfaz, _simulacion: &Simulacion) {}
}
