use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdSonido};
use crate::utilidades::{Azar, barrido, estallido, mezclar, zumbido};

pub struct SonidosDeLaCarga {
    carga: IdSonido,
    fijado: IdSonido,
    tiro: IdSonido,
    estallido: IdSonido,
    cosecha: IdSonido,
}

pub fn ondas_de_la_carga(azar: &mut Azar) -> [Vec<f32>; 5] {
    [
        mezclar(
            &barrido(260.0, 1040.0, 0.6, 0.12),
            &zumbido(130.0, 520.0, 0.6, 0.07, 12.0),
        ),
        mezclar(
            &barrido(1760.0, 1760.0, 0.07, 0.16),
            &barrido(2350.0, 2350.0, 0.12, 0.09),
        ),
        mezclar(
            &barrido(900.0, 300.0, 0.35, 0.2),
            &estallido(0.3, 0.6, 0.12, azar),
        ),
        mezclar(
            &estallido(0.7, 0.1, 0.42, azar),
            &barrido(180.0, 40.0, 0.6, 0.35),
        ),
        mezclar(
            &barrido(880.0, 1320.0, 0.25, 0.12),
            &barrido(1320.0, 1760.0, 0.35, 0.08),
        ),
    ]
}

impl SonidosDeLaCarga {
    pub fn crear(altavoz: &mut Altavoz, azar: &mut Azar) -> Self {
        let [carga, fijado, tiro, estallido, cosecha] = ondas_de_la_carga(azar);
        Self {
            carga: altavoz.registrar(&carga),
            fijado: altavoz.registrar(&fijado),
            tiro: altavoz.registrar(&tiro),
            estallido: altavoz.registrar(&estallido),
            cosecha: altavoz.registrar(&cosecha),
        }
    }

    pub fn de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::CargaIniciada => Some(self.carga),
            Suceso::BlancoFijado => Some(self.fijado),
            Suceso::TiroCargado => Some(self.tiro),
            Suceso::EstallidoCargado => Some(self.estallido),
            Suceso::Cosecha(_) => Some(self.cosecha),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::ondas_de_la_carga;
    use crate::utilidades::Azar;

    fn rms(onda: &[f32]) -> f32 {
        (onda.iter().map(|muestra| muestra * muestra).sum::<f32>() / onda.len() as f32).sqrt()
    }

    #[test]
    fn los_sonidos_de_la_carga_suenan_sin_saturar() {
        let ondas = ondas_de_la_carga(&mut Azar::nuevo(7));
        for onda in &ondas {
            let pico = onda
                .iter()
                .fold(0.0f32, |pico, muestra| pico.max(muestra.abs()));
            assert!(pico <= 1.0, "pico {pico}");
            assert!(rms(onda) > 0.02, "rms {}", rms(onda));
        }
    }
}
