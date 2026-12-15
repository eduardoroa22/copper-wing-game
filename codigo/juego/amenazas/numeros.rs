use glam::Vec2;

use super::Amenazas;
use crate::juego::coreografia::{Lado, Maniobra};
use crate::juego::enjambre::Escuadra;
use crate::juego::sucesos::Suceso;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Numero {
    Segadores(Escuadra),
    Desgranadoras { lado: Lado, pareja: bool },
    Empacadora(Lado),
    Tolva { sueltas: usize },
}

impl Amenazas {
    pub fn lanzar(&mut self, numero: Numero, objetivo: Vec2, sucesos: &mut Vec<Suceso>) {
        let armadas = self.armadas;
        match numero {
            Numero::Segadores(escuadra) => {
                if matches!(escuadra.maniobra, Maniobra::DesdeAtras { .. }) {
                    sucesos.push(Suceso::AtaqueDesdeAtras);
                }
                let escuadra = Escuadra {
                    armada: escuadra.armada && armadas,
                    ..escuadra
                };
                self.enjambre.lanzar_escuadra(escuadra, objetivo);
            }
            Numero::Desgranadoras { lado, pareja } => {
                sucesos.push(Suceso::AtaqueDesdeAtras);
                self.flota
                    .lanzar_desgranadoras(lado, pareja, objetivo, armadas);
            }
            Numero::Empacadora(lado) => {
                sucesos.push(Suceso::AtaqueDesdeAtras);
                sucesos.push(Suceso::EmpacadoraLlega);
                self.flota.lanzar_empacadora(lado, objetivo, armadas);
            }
            Numero::Tolva { sueltas } => {
                sucesos.push(Suceso::TolvaLlega);
                self.flota.lanzar_tolva(objetivo, sueltas);
            }
        }
    }
}
