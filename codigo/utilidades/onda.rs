use std::f32::consts::TAU;

use super::Azar;

pub const FRECUENCIA_DE_MUESTREO: u32 = 44_100;

const CAIDA_DEL_VOLUMEN: f32 = 4.5;
const PESO_DEL_ARMONICO: f32 = 0.25;
const PESO_DEL_PULSO: f32 = 0.3;
const ENTRADA_SUAVE: f32 = 0.004;
const ARMONICOS_DEL_ZUMBIDO: u32 = 6;
const PESO_DEL_TEMBLOR: f32 = 0.35;
const FORMA_DE_LA_LLEGADA: f32 = 0.7;

fn cantidad_de_muestras(duracion: f32) -> usize {
    (duracion * FRECUENCIA_DE_MUESTREO as f32) as usize
}

fn envolvente(avance: f32, duracion: f32) -> f32 {
    let entrada = (avance * duracion / ENTRADA_SUAVE).min(1.0);
    entrada * (-CAIDA_DEL_VOLUMEN * avance).exp() * (1.0 - avance)
}

pub fn barrido(desde: f32, hasta: f32, duracion: f32, volumen: f32) -> Vec<f32> {
    let total = cantidad_de_muestras(duracion).max(1);
    let mut fase = 0.0f32;
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            let frecuencia = desde * (hasta / desde).powf(avance);
            fase += TAU * frecuencia / FRECUENCIA_DE_MUESTREO as f32;
            let timbre = fase.sin() + PESO_DEL_ARMONICO * (fase * 2.0).sin();
            timbre * envolvente(avance, duracion) * volumen
        })
        .collect()
}

pub fn estallido(duracion: f32, suavidad: f32, volumen: f32, azar: &mut Azar) -> Vec<f32> {
    let total = cantidad_de_muestras(duracion).max(1);
    let mut filtrado = 0.0f32;
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            filtrado += (azar.entre(-1.0, 1.0) - filtrado) * suavidad;
            filtrado * envolvente(avance, duracion) * volumen / suavidad.sqrt()
        })
        .collect()
}

pub fn ronroneo(frecuencia: f32, ciclos: u32, pulsos: u32, volumen: f32) -> Vec<f32> {
    let total = cantidad_de_muestras(ciclos as f32 / frecuencia).max(1);
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            let fase = TAU * ciclos as f32 * avance;
            let pulso = 1.0 - PESO_DEL_PULSO * (0.5 + 0.5 * (TAU * pulsos as f32 * avance).cos());
            let timbre = fase.sin() + PESO_DEL_ARMONICO * (fase * 2.0).sin();
            timbre * pulso * volumen
        })
        .collect()
}

pub fn zumbido(desde: f32, hasta: f32, duracion: f32, volumen: f32, temblor: f32) -> Vec<f32> {
    let total = cantidad_de_muestras(duracion).max(1);
    let mut fase = 0.0f32;
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            let frecuencia = desde * (hasta / desde).powf(avance);
            fase += TAU * frecuencia / FRECUENCIA_DE_MUESTREO as f32;
            let sierra: f32 = (1..=ARMONICOS_DEL_ZUMBIDO)
                .map(|armonico| (fase * armonico as f32).sin() / armonico as f32)
                .sum();
            let segundos = avance * duracion;
            let pulso = 1.0 - PESO_DEL_TEMBLOR * (0.5 + 0.5 * (TAU * temblor * segundos).cos());
            let llegada = (std::f32::consts::PI * avance)
                .sin()
                .powf(FORMA_DE_LA_LLEGADA);
            sierra * pulso * llegada * volumen
        })
        .collect()
}

pub fn mezclar(primera: &[f32], segunda: &[f32]) -> Vec<f32> {
    let total = primera.len().max(segunda.len());
    (0..total)
        .map(|indice| {
            let suma = primera.get(indice).unwrap_or(&0.0) + segunda.get(indice).unwrap_or(&0.0);
            suma.clamp(-1.0, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::{Azar, FRECUENCIA_DE_MUESTREO, barrido, estallido, mezclar, ronroneo, zumbido};

    fn esta_en_rango(onda: &[f32]) -> bool {
        onda.iter().all(|valor| (-1.0..=1.0).contains(valor))
    }

    #[test]
    fn el_barrido_dura_lo_pedido_y_termina_en_silencio() {
        let onda = barrido(1200.0, 300.0, 0.5, 0.5);
        assert_eq!(onda.len(), FRECUENCIA_DE_MUESTREO as usize / 2);
        assert!(esta_en_rango(&onda));
        assert!(onda[onda.len() - 1].abs() < 0.01);
    }

    #[test]
    fn el_estallido_no_satura() {
        let onda = estallido(0.4, 0.2, 0.4, &mut Azar::nuevo(5));
        assert!(esta_en_rango(&onda));
        assert!(onda.iter().any(|valor| valor.abs() > 0.02));
    }

    #[test]
    fn el_ronroneo_empalma_al_repetirse() {
        let onda = ronroneo(70.0, 140, 24, 0.2);
        assert!(onda[0].abs() < 0.01);
        assert!((onda[onda.len() - 1] - onda[0]).abs() < 0.05);
    }

    #[test]
    fn el_zumbido_llega_y_se_va_sin_saturar() {
        let onda = zumbido(110.0, 104.0, 1.6, 0.22, 18.0);
        assert!(esta_en_rango(&onda));
        assert!(onda[0].abs() < 0.01);
        assert!(onda[onda.len() - 1].abs() < 0.02);
        assert!(onda[onda.len() / 2..].iter().any(|valor| valor.abs() > 0.2));
    }

    #[test]
    fn mezclar_conserva_la_onda_mas_larga() {
        assert_eq!(mezclar(&[0.5, 0.5], &[0.25]), vec![0.75, 0.5]);
    }
}
