use glam::Vec2;

use super::Amenazas;
use crate::juego::coreografia::{Lado, Maniobra};
use crate::juego::enjambre::Escuadra;
use crate::juego::sucesos::Suceso;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Numero {
    Segadores(Escuadra),
    Empacadora(Lado),
    Tolva { sueltas: usize },
    PilotoAliado,
    Guia,
    Trasplantadora,
    Achicadora,
    Bagre,
    HileraDorada,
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
            Numero::Empacadora(lado) => {
                sucesos.push(Suceso::AtaqueDesdeAtras);
                sucesos.push(Suceso::EmpacadoraLlega);
                self.flota.lanzar_empacadora(lado, objetivo, armadas);
            }
            Numero::PilotoAliado => sucesos.push(Suceso::MateoPideAyuda),
            Numero::Guia => sucesos.push(Suceso::MateoGuia),
            Numero::Bagre => sucesos.push(Suceso::PasaElBagre),
            Numero::HileraDorada => sucesos.push(Suceso::HileraDorada),
            Numero::Trasplantadora => {
                sucesos.push(Suceso::TrasplantadoraLlega);
                self.flotantes.lanzar_trasplantadora(objetivo);
            }
            Numero::Achicadora => {
                sucesos.push(Suceso::AchicadoraLlega);
                self.flotantes.lanzar_achicadora(objetivo);
            }
            Numero::Tolva { sueltas } => {
                sucesos.push(Suceso::TolvaLlega);
                self.flota.lanzar_tolva(objetivo, sueltas);
            }
        }
    }
}
