use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdSonido};
use crate::utilidades::{Azar, barrido, estallido, mezclar, zumbido};

pub struct SonidosDeLosEncuentros {
    auxilio: IdSonido,
    premio: IdSonido,
    retirada: IdSonido,
    escudo_roto: IdSonido,
    mecha: IdSonido,
}

pub fn ondas_de_los_encuentros(azar: &mut Azar) -> [Vec<f32>; 5] {
    [
        mezclar(
            &zumbido(740.0, 740.0, 0.5, 0.14, 7.0),
            &barrido(370.0, 555.0, 0.7, 0.12),
        ),
        mezclar(
            &barrido(523.0, 784.0, 0.35, 0.15),
            &barrido(784.0, 1046.0, 0.7, 0.13),
        ),
        mezclar(
            &barrido(420.0, 190.0, 0.9, 0.18),
            &estallido(0.7, 0.2, 0.12, azar),
        ),
        mezclar(
            &estallido(0.5, 0.35, 0.34, azar),
            &barrido(900.0, 140.0, 0.4, 0.2),
        ),
        mezclar(
            &barrido(1700.0, 2300.0, 0.1, 0.16),
            &estallido(0.06, 0.7, 0.1, azar),
        ),
    ]
}

impl SonidosDeLosEncuentros {
    pub fn crear(altavoz: &mut Altavoz, azar: &mut Azar) -> Self {
        let [auxilio, premio, retirada, escudo_roto, mecha] = ondas_de_los_encuentros(azar);
        Self {
            auxilio: altavoz.registrar(&auxilio),
            premio: altavoz.registrar(&premio),
            retirada: altavoz.registrar(&retirada),
            escudo_roto: altavoz.registrar(&escudo_roto),
            mecha: altavoz.registrar(&mecha),
        }
    }

    pub fn de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::MateoPideAyuda => Some(self.auxilio),
            Suceso::MateoSalvado | Suceso::TerrazasLimpias => Some(self.premio),
            Suceso::MateoSeRetira => Some(self.retirada),
            Suceso::EscudoRoto => Some(self.escudo_roto),
            Suceso::MinaEncendida => Some(self.mecha),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::ondas_de_los_encuentros;
    use crate::utilidades::Azar;

    #[test]
    fn los_sonidos_de_los_encuentros_suenan_sin_saturar() {
        for (indice, onda) in ondas_de_los_encuentros(&mut Azar::nuevo(7))
            .iter()
            .enumerate()
        {
            let pico = onda
                .iter()
                .fold(0.0f32, |pico, valor| pico.max(valor.abs()));
            let energia = onda.iter().map(|valor| valor * valor).sum::<f32>();
            let rms = (energia / onda.len() as f32).sqrt();
            println!("{indice}: pico {pico:.2}, rms {rms:.3}");
            assert!(pico <= 1.0 && rms > 0.02, "{indice}: {pico} {rms}");
        }
    }
}
