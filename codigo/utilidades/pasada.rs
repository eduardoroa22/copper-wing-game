use std::f32::consts::{PI, TAU};

use super::Azar;
use super::onda::FRECUENCIA_DE_MUESTREO;

const NITIDEZ_DE_LA_CUMBRE: f32 = 7.0;
const ARMONICOS: [f32; 3] = [1.0, 0.45, 0.2];
const SUAVIDAD_LEJANA: f32 = 0.04;
const SUAVIDAD_CERCANA: f32 = 0.35;
const FORMA_DE_LOS_BORDES: f32 = 0.3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pasada {
    pub frecuencia: f32,
    pub caida: f32,
    pub duracion: f32,
    pub cumbre: f32,
    pub soplo: f32,
    pub volumen: f32,
}

pub fn pasada(forma: &Pasada, azar: &mut Azar) -> Vec<f32> {
    let total = ((forma.duracion * FRECUENCIA_DE_MUESTREO as f32) as usize).max(1);
    let mut fase = 0.0f32;
    let mut filtrado = 0.0f32;
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            let lejania = (avance - forma.cumbre) * NITIDEZ_DE_LA_CUMBRE;
            let efecto = -lejania / (1.0 + lejania * lejania).sqrt();
            let frecuencia = forma.frecuencia * (1.0 + 0.5 * forma.caida * efecto);
            fase += TAU * frecuencia / FRECUENCIA_DE_MUESTREO as f32;
            let tono: f32 = ARMONICOS
                .iter()
                .enumerate()
                .map(|(orden, peso)| peso * (fase * (orden + 1) as f32).sin())
                .sum();
            let cercania = 1.0 / (1.0 + lejania * lejania);
            let suavidad = SUAVIDAD_LEJANA + (SUAVIDAD_CERCANA - SUAVIDAD_LEJANA) * cercania;
            filtrado += (azar.entre(-1.0, 1.0) - filtrado) * suavidad;
            let soplo = filtrado / suavidad.sqrt();
            let bordes = (PI * avance).sin().powf(FORMA_DE_LOS_BORDES);
            let mezcla = tono * (1.0 - forma.soplo) + soplo * forma.soplo;
            mezcla * cercania * bordes * forma.volumen
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::{Pasada, pasada};
    use crate::utilidades::{Azar, FRECUENCIA_DE_MUESTREO};

    const FORMA: Pasada = Pasada {
        frecuencia: 330.0,
        caida: 0.4,
        duracion: 2.4,
        cumbre: 0.6,
        soplo: 0.35,
        volumen: 0.35,
    };

    fn eficaz(tramo: &[f32]) -> f32 {
        (tramo.iter().map(|muestra| muestra * muestra).sum::<f32>() / tramo.len() as f32).sqrt()
    }

    fn cruces(tramo: &[f32]) -> usize {
        tramo
            .windows(2)
            .filter(|par| (par[0] < 0.0) != (par[1] < 0.0))
            .count()
    }

    #[test]
    fn sube_hasta_la_cumbre_y_luego_baja() {
        let onda = pasada(&FORMA, &mut Azar::nuevo(3));
        let decimo = onda.len() / 10;
        let inicio = eficaz(&onda[decimo..2 * decimo]);
        let cumbre =
            eficaz(&onda[(onda.len() * 6 / 10 - decimo / 2)..(onda.len() * 6 / 10 + decimo / 2)]);
        let final_ = eficaz(&onda[8 * decimo..9 * decimo]);
        assert!(cumbre > 3.0 * inicio && cumbre > 2.0 * final_);
        assert!(cumbre > 0.05 && cumbre < 0.35);
        assert!(onda.iter().all(|muestra| muestra.abs() < 1.0));
    }

    #[test]
    fn el_tono_es_mas_agudo_al_llegar_que_al_irse() {
        let sin_soplo = Pasada {
            soplo: 0.0,
            ..FORMA
        };
        let onda = pasada(&sin_soplo, &mut Azar::nuevo(3));
        let ventana = FRECUENCIA_DE_MUESTREO as usize / 5;
        let cumbre = onda.len() * 6 / 10;
        let llegada = cruces(&onda[cumbre - 2 * ventana..cumbre - ventana]);
        let ida = cruces(&onda[cumbre + ventana..cumbre + 2 * ventana]);
        assert!(llegada as f32 > ida as f32 * 1.2, "{llegada} {ida}");
        assert!(ida as f32 / 0.2 > 2.0 * 100.0);
    }
}
