use super::Simulacion;
use crate::motor::Interfaz;

impl Simulacion {
    pub fn anotar_efectos_en(&self, _interfaz: &mut Interfaz) {}

    pub fn banco_de_niebla(&self) -> f32 {
        0.0
    }
}
