use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdSonido};
use crate::utilidades::{Azar, barrido, estallido, mezclar, zumbido};

pub struct SonidosDeLaArena {
    sacacorchos: IdSonido,
    rebote: IdSonido,
    vuelta: IdSonido,
    apertura: IdSonido,
    perimetro: IdSonido,
    despejado: IdSonido,
}

pub fn ondas_de_la_arena(azar: &mut Azar) -> [Vec<f32>; 6] {
    [
        mezclar(
            &estallido(0.75, 0.35, 0.22, azar),
            &zumbido(220.0, 760.0, 0.7, 0.14, 14.0),
        ),
        mezclar(
            &barrido(2600.0, 1500.0, 0.14, 0.2),
            &estallido(0.1, 0.8, 0.14, azar),
        ),
        mezclar(
            &estallido(1.1, 0.18, 0.26, azar),
            &barrido(110.0, 330.0, 1.0, 0.16),
        ),
        mezclar(
            &barrido(330.0, 660.0, 0.5, 0.15),
            &barrido(495.0, 990.0, 0.7, 0.1),
        ),
        mezclar(
            &zumbido(620.0, 620.0, 0.5, 0.16, 8.0),
            &barrido(310.0, 310.0, 0.5, 0.1),
        ),
        mezclar(
            &barrido(660.0, 880.0, 0.3, 0.14),
            &barrido(880.0, 1320.0, 0.6, 0.1),
        ),
    ]
}

impl SonidosDeLaArena {
    pub fn crear(altavoz: &mut Altavoz, azar: &mut Azar) -> Self {
        let [sacacorchos, rebote, vuelta, apertura, perimetro, despejado] = ondas_de_la_arena(azar);
        Self {
            sacacorchos: altavoz.registrar(&sacacorchos),
            rebote: altavoz.registrar(&rebote),
            vuelta: altavoz.registrar(&vuelta),
            apertura: altavoz.registrar(&apertura),
            perimetro: altavoz.registrar(&perimetro),
            despejado: altavoz.registrar(&despejado),
        }
    }

    pub fn de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::Sacacorchos => Some(self.sacacorchos),
            Suceso::TiroDesviado => Some(self.rebote),
            Suceso::VueltaEnU => Some(self.vuelta),
            Suceso::ArenaAbierta => Some(self.apertura),
            Suceso::PerimetroAvisa => Some(self.perimetro),
            Suceso::ArenaDespejada => Some(self.despejado),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::ondas_de_la_arena;
    use crate::utilidades::Azar;

    #[test]
    fn los_sonidos_de_la_arena_suenan_sin_saturar() {
        for (indice, onda) in ondas_de_la_arena(&mut Azar::nuevo(7)).iter().enumerate() {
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
