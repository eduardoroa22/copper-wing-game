use super::cinematica::Cinematica;
use super::partida::Partida;
use crate::motor::{Almacen, Altavoz, Entrada, Escena, Juego};
use crate::utilidades::Resultado;

pub struct AlaDeCobre {
    cinematica: Option<Cinematica>,
    partida: Partida,
}

impl Juego for AlaDeCobre {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        let partida = Partida::crear(almacen)?;
        let cinematica = Cinematica::crear(almacen, partida.modelos())?;
        Ok(Self {
            cinematica: Some(cinematica),
            partida,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, altavoz: &mut Altavoz, delta: f32) {
        let Some(cinematica) = &mut self.cinematica else {
            self.partida.actualizar(entrada, altavoz, delta);
            return;
        };
        let pistas = cinematica.actualizar(entrada, delta);
        self.partida.sonidos().anunciar(&pistas, altavoz);
        if cinematica.termino() {
            self.cinematica = None;
            self.partida.sonidos().empezar_musica(altavoz);
        }
    }

    fn componer(&self, escena: &mut Escena) {
        match &self.cinematica {
            Some(cinematica) => cinematica.componer(escena),
            None => self.partida.componer(escena),
        }
    }
}
