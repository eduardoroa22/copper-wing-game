use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdSonido};
use crate::utilidades::{Azar, barrido, estallido, mezclar, zumbido};

pub struct SonidosDelTrillador {
    acelera: IdSonido,
    prepara: IdSonido,
    puas: IdSonido,
    vapor: IdSonido,
}

pub fn ondas_del_trillador(azar: &mut Azar) -> [Vec<f32>; 4] {
    [
        mezclar(
            &zumbido(60.0, 380.0, 1.2, 0.16, 22.0),
            &estallido(1.2, 0.5, 0.06, azar),
        ),
        mezclar(
            &zumbido(240.0, 900.0, 0.8, 0.18, 16.0),
            &barrido(120.0, 180.0, 0.8, 0.14),
        ),
        mezclar(
            &barrido(1900.0, 420.0, 0.22, 0.2),
            &estallido(0.25, 0.4, 0.28, azar),
        ),
        mezclar(
            &estallido(2.2, 0.75, 0.3, azar),
            &barrido(380.0, 60.0, 1.6, 0.26),
        ),
    ]
}

impl SonidosDelTrillador {
    pub fn crear(altavoz: &mut Altavoz, azar: &mut Azar) -> Self {
        let [acelera, prepara, puas, vapor] = ondas_del_trillador(azar);
        Self {
            acelera: altavoz.registrar(&acelera),
            prepara: altavoz.registrar(&prepara),
            puas: altavoz.registrar(&puas),
            vapor: altavoz.registrar(&vapor),
        }
    }

    pub fn de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::JefeAcelera => Some(self.acelera),
            Suceso::JefePreparaPuas => Some(self.prepara),
            Suceso::JefeLanzaPuas => Some(self.puas),
            Suceso::JefeSobrecalentado => Some(self.vapor),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::ondas_del_trillador;
    use crate::utilidades::Azar;

    #[test]
    fn los_sonidos_del_trillador_suenan_sin_saturar() {
        for (indice, onda) in ondas_del_trillador(&mut Azar::nuevo(7)).iter().enumerate() {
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
