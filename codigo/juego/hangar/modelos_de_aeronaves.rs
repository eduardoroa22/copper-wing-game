use super::aeronave::Aeronave;
use crate::juego::armas::{Pieza, TipoDeMisil};
use crate::motor::{Almacen, IdModelo};
use crate::utilidades::Resultado;

#[derive(Clone, Copy)]
pub struct ModelosDeAeronaves {
    cascos: [IdModelo; Aeronave::TODAS.len()],
    buscador: IdModelo,
    enjambre: IdModelo,
    trueno: IdModelo,
    racimo: IdModelo,
    ametralladora: IdModelo,
    remachador: IdModelo,
    pub dron: IdModelo,
}

impl ModelosDeAeronaves {
    pub fn cargar(almacen: &mut Almacen, cobre: IdModelo) -> Resultado<Self> {
        let mut cascos = [cobre; Aeronave::TODAS.len()];
        for aeronave in &Aeronave::TODAS[1..] {
            cascos[*aeronave as usize] = almacen.cargar_modelo(aeronave.ficha().modelo)?;
        }
        Ok(Self {
            cascos,
            buscador: almacen.cargar_modelo("misil_buscador.glb")?,
            enjambre: almacen.cargar_modelo("misil_enjambre.glb")?,
            trueno: almacen.cargar_modelo("misil_trueno.glb")?,
            racimo: almacen.cargar_modelo("misil_racimo.glb")?,
            ametralladora: almacen.cargar_modelo("ametralladora.glb")?,
            remachador: almacen.cargar_modelo("remachador.glb")?,
            dron: almacen.cargar_modelo("dron.glb")?,
        })
    }

    pub fn casco(&self, aeronave: Aeronave) -> IdModelo {
        self.cascos[aeronave as usize]
    }

    pub fn pieza(&self, pieza: Pieza) -> IdModelo {
        match pieza {
            Pieza::Ametralladora => self.ametralladora,
            Pieza::Remachador => self.remachador,
        }
    }

    pub fn misil(&self, tipo: TipoDeMisil) -> IdModelo {
        match tipo {
            TipoDeMisil::Buscador => self.buscador,
            TipoDeMisil::Enjambre | TipoDeMisil::Semilla => self.enjambre,
            TipoDeMisil::Trueno => self.trueno,
            TipoDeMisil::Racimo => self.racimo,
        }
    }
}
