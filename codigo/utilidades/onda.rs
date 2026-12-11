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
const RETARDOS_METALICOS: [f32; 4] = [0.011, 0.017, 0.023, 0.031];
const REALIMENTACION_METALICA: f32 = 0.46;
const MEZCLA_HUMEDA: f32 = 0.36;
const PESO_SECO: f32 = 0.8;
const COLA_METALICA: f32 = 0.32;
const APAGADO_DE_LA_COLA: f32 = 0.03;
const ARMONICOS_DEL_FRAGOR: [f32; 4] = [1.0, 0.5, 0.3, 0.18];
const PESO_DEL_RUIDO_DEL_FRAGOR: f32 = 0.9;
const SUAVIDAD_DEL_FRAGOR: f32 = 0.05;
const FUNDIDO_DEL_BUCLE: f32 = 0.25;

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

pub fn rafaga(duracion: f32, suavidad: f32, volumen: f32, azar: &mut Azar) -> Vec<f32> {
    let total = cantidad_de_muestras(duracion).max(1);
    let mut filtrado = 0.0f32;
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            filtrado += (azar.entre(-1.0, 1.0) - filtrado) * suavidad;
            let llegada = (std::f32::consts::PI * avance)
                .sin()
                .powf(FORMA_DE_LA_LLEGADA);
            filtrado * llegada * volumen / suavidad.sqrt()
        })
        .collect()
}

pub fn fragor(
    frecuencia: f32,
    ciclos: u32,
    latidos: u32,
    volumen: f32,
    azar: &mut Azar,
) -> Vec<f32> {
    let total = cantidad_de_muestras(ciclos as f32 / frecuencia).max(1);
    let fundido = cantidad_de_muestras(FUNDIDO_DEL_BUCLE).min(total / 2);
    let mut filtrado = 0.0f32;
    let ruido: Vec<f32> = (0..total + fundido)
        .map(|_| {
            filtrado += (azar.entre(-1.0, 1.0) - filtrado) * SUAVIDAD_DEL_FRAGOR;
            filtrado / SUAVIDAD_DEL_FRAGOR.sqrt()
        })
        .collect();
    (0..total)
        .map(|indice| {
            let avance = indice as f32 / total as f32;
            let fase = TAU * ciclos as f32 * avance;
            let tono: f32 = ARMONICOS_DEL_FRAGOR
                .iter()
                .enumerate()
                .map(|(orden, peso)| peso * (fase * (orden + 1) as f32).sin())
                .sum();
            let mezcla = (indice as f32 / fundido.max(1) as f32).min(1.0);
            let soplo = ruido[indice] * mezcla
                + ruido[total + indice.min(fundido.saturating_sub(1))] * (1.0 - mezcla);
            let latido = 1.0 - PESO_DEL_PULSO * (0.5 + 0.5 * (TAU * latidos as f32 * avance).cos());
            (tono * 0.5 + soplo * PESO_DEL_RUIDO_DEL_FRAGOR) * latido * volumen
        })
        .collect()
}

pub fn retrasar(onda: &[f32], segundos: f32) -> Vec<f32> {
    std::iter::repeat_n(0.0, cantidad_de_muestras(segundos))
        .chain(onda.iter().copied())
        .collect()
}

pub fn reverberar_metalico(onda: &[f32]) -> Vec<f32> {
    let total = onda.len() + cantidad_de_muestras(COLA_METALICA);
    let mut humeda = vec![0.0f32; total];
    let mut peine = vec![0.0f32; total];
    for retardo in RETARDOS_METALICOS {
        let paso = cantidad_de_muestras(retardo);
        for indice in paso..total {
            let seca = onda.get(indice - paso).copied().unwrap_or(0.0);
            peine[indice] = seca + REALIMENTACION_METALICA * peine[indice - paso];
            humeda[indice] += peine[indice];
        }
        peine.fill(0.0);
    }
    let apagado = cantidad_de_muestras(APAGADO_DE_LA_COLA) as f32;
    humeda
        .iter()
        .enumerate()
        .map(|(indice, eco)| {
            let seca = onda.get(indice).copied().unwrap_or(0.0);
            let cierre = ((total - indice) as f32 / apagado).min(1.0);
            ((seca * PESO_SECO + MEZCLA_HUMEDA * eco) * cierre).clamp(-1.0, 1.0)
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
    use super::{
        Azar, FRECUENCIA_DE_MUESTREO, RETARDOS_METALICOS, barrido, estallido, fragor, mezclar,
        rafaga, retrasar, reverberar_metalico, ronroneo, zumbido,
    };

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

    fn autocorrelacion(onda: &[f32], retardo: usize) -> f32 {
        onda.iter()
            .zip(onda.iter().skip(retardo))
            .map(|(una, otra)| una * otra)
            .sum()
    }

    #[test]
    fn la_reverberacion_metalica_alarga_sin_saturar_y_repite_en_sus_retardos() {
        let golpe = estallido(0.004, 0.9, 0.9, &mut Azar::nuevo(9));
        let eco = reverberar_metalico(&golpe);
        assert!(esta_en_rango(&eco));
        let cola = (eco.len() - golpe.len()) as f32 / FRECUENCIA_DE_MUESTREO as f32;
        assert!(cola > 0.2);
        let muestras = |segundos: f32| (segundos * FRECUENCIA_DE_MUESTREO as f32) as usize;
        let referencia = autocorrelacion(&eco, muestras(0.007)).abs();
        for retardo in RETARDOS_METALICOS {
            assert!(autocorrelacion(&eco, muestras(retardo)) > 4.0 * referencia);
        }
        assert!(eco[eco.len() - 1].abs() < 0.001);
        let fuerte = reverberar_metalico(&barrido(300.0, 200.0, 0.5, 1.0));
        assert!(esta_en_rango(&fuerte));
    }

    #[test]
    fn el_fragor_empalma_y_late() {
        let onda = fragor(110.0, 275, 3, 0.2, &mut Azar::nuevo(3));
        assert_eq!(onda.len(), (2.5 * FRECUENCIA_DE_MUESTREO as f32) as usize);
        assert!(esta_en_rango(&onda));
        assert!((onda[onda.len() - 1] - onda[0]).abs() < 0.05);
    }

    #[test]
    fn la_rafaga_sube_y_baja() {
        let onda = rafaga(1.0, 0.2, 0.3, &mut Azar::nuevo(4));
        assert!(onda[0].abs() < 0.01);
        assert!(
            onda[onda.len() / 2 - 2000..onda.len() / 2 + 2000]
                .iter()
                .any(|valor| valor.abs() > 0.1)
        );
        assert_eq!(
            retrasar(&[0.5], 2.0 / FRECUENCIA_DE_MUESTREO as f32),
            vec![0.0, 0.0, 0.5]
        );
    }
}
