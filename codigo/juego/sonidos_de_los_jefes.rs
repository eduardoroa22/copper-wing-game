use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdSonido};
use crate::utilidades::{Azar, barrido, estallido, mezclar, zumbido};

pub struct SonidosDeLosJefes {
    acelera: IdSonido,
    prepara: IdSonido,
    puas: IdSonido,
    vapor: IdSonido,
    ojo: IdSonido,
    tambor: IdSonido,
    freno: IdSonido,
}

pub fn ondas_de_los_jefes(azar: &mut Azar) -> [Vec<f32>; 7] {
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
        mezclar(
            &barrido(520.0, 1480.0, 1.1, 0.12),
            &zumbido(260.0, 740.0, 1.1, 0.12, 18.0),
        ),
        mezclar(
            &zumbido(48.0, 130.0, 1.8, 0.22, 11.0),
            &estallido(1.2, 0.2, 0.2, azar),
        ),
        mezclar(
            &barrido(300.0, 45.0, 1.1, 0.26),
            &estallido(0.6, 0.5, 0.16, azar),
        ),
    ]
}

impl SonidosDeLosJefes {
    pub fn crear(altavoz: &mut Altavoz, azar: &mut Azar) -> Self {
        let [acelera, prepara, puas, vapor, ojo, tambor, freno] = ondas_de_los_jefes(azar);
        Self {
            acelera: altavoz.registrar(&acelera),
            prepara: altavoz.registrar(&prepara),
            puas: altavoz.registrar(&puas),
            vapor: altavoz.registrar(&vapor),
            ojo: altavoz.registrar(&ojo),
            tambor: altavoz.registrar(&tambor),
            freno: altavoz.registrar(&freno),
        }
    }

    pub fn de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::JefeAcelera => Some(self.acelera),
            Suceso::JefePreparaPuas => Some(self.prepara),
            Suceso::JefeLanzaPuas => Some(self.puas),
            Suceso::JefeSobrecalentado => Some(self.vapor),
            Suceso::OjoApunta => Some(self.ojo),
            Suceso::TamborAlDescubierto => Some(self.tambor),
            Suceso::TamborFrenado => Some(self.freno),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::ondas_de_los_jefes;
    use crate::utilidades::Azar;

    #[test]
    fn los_sonidos_de_los_jefes_suenan_sin_saturar() {
        for (indice, onda) in ondas_de_los_jefes(&mut Azar::nuevo(7)).iter().enumerate() {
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
