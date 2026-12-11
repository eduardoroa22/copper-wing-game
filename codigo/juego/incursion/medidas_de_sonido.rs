use std::f32::consts::TAU;

use super::sonidos::{
    onda_de_la_alarma_de_expulsion, onda_de_la_despresurizacion, onda_del_crujido,
    onda_del_golpe_de_aire, onda_del_horno,
};
use crate::juego::cinematica::sonido_del_teletipo;
use crate::utilidades::{
    Azar, FRECUENCIA_DE_MUESTREO, barrido, estallido, mezclar, reverberar_metalico, ronroneo,
};

const VENTANA: usize = 8192;
const FRECUENCIA_MINIMA: f32 = 40.0;
const FRECUENCIA_MAXIMA: f32 = 4000.0;
const PASO_DE_FRECUENCIA: f32 = 5.0;
const VOLUMEN_DEL_HORNO: f32 = -9.0;
const VOLUMEN_DEL_MOTOR_EN_REPOSO: f32 = -15.0;

struct Medida {
    rms: f32,
    pico: f32,
    dominante: f32,
    graves: f32,
}

fn decibelios(valor: f32) -> f32 {
    20.0 * valor.max(1e-6).log10()
}

fn potencia_en(ventana: &[f32], frecuencia: f32) -> f32 {
    let giro = TAU * frecuencia / FRECUENCIA_DE_MUESTREO as f32;
    let coeficiente = 2.0 * giro.cos();
    let (mut previo, mut anterior) = (0.0f32, 0.0f32);
    for (indice, valor) in ventana.iter().enumerate() {
        let hann = 0.5 - 0.5 * (TAU * indice as f32 / ventana.len() as f32).cos();
        let actual = valor * hann + coeficiente * previo - anterior;
        anterior = previo;
        previo = actual;
    }
    previo * previo + anterior * anterior - coeficiente * previo * anterior
}

fn ventana_mas_fuerte(onda: &[f32]) -> &[f32] {
    if onda.len() <= VENTANA {
        return onda;
    }
    let energia = |inicio: usize| {
        onda[inicio..inicio + VENTANA]
            .iter()
            .map(|v| v * v)
            .sum::<f32>()
    };
    let mejor = (0..onda.len() - VENTANA)
        .step_by(VENTANA / 4)
        .max_by(|una, otra| energia(*una).total_cmp(&energia(*otra)))
        .unwrap_or(0);
    &onda[mejor..mejor + VENTANA]
}

fn medir(onda: &[f32], volumen: f32) -> Medida {
    let ganancia = 10f32.powf(volumen / 20.0);
    let activa: Vec<f32> = onda.iter().map(|valor| valor * ganancia).collect();
    let fuerte = ventana_mas_fuerte(&activa);
    let rms = (fuerte.iter().map(|v| v * v).sum::<f32>() / fuerte.len() as f32).sqrt();
    let pico = activa
        .iter()
        .fold(0.0f32, |pico, valor| pico.max(valor.abs()));
    let pasos = ((FRECUENCIA_MAXIMA - FRECUENCIA_MINIMA) / PASO_DE_FRECUENCIA) as usize;
    let espectro: Vec<(f32, f32)> = (0..=pasos)
        .map(|paso| FRECUENCIA_MINIMA + paso as f32 * PASO_DE_FRECUENCIA)
        .map(|frecuencia| (frecuencia, potencia_en(fuerte, frecuencia)))
        .collect();
    let total: f32 = espectro.iter().map(|(_, potencia)| potencia).sum();
    let graves: f32 = espectro
        .iter()
        .filter(|(frecuencia, _)| *frecuencia < 100.0)
        .map(|(_, potencia)| potencia)
        .sum();
    let dominante = espectro
        .iter()
        .max_by(|una, otra| una.1.total_cmp(&otra.1))
        .map_or(0.0, |(frecuencia, _)| *frecuencia);
    Medida {
        rms: decibelios(rms),
        pico: decibelios(pico),
        dominante,
        graves: graves / total.max(1e-9),
    }
}

#[test]
fn los_sonidos_del_interior_suenan_como_los_aprobados_y_sin_graves_mudos() {
    let mut azar = Azar::nuevo(11);
    let aprobados = [
        (
            "alarma (exterior)",
            mezclar(
                &barrido(330.0, 660.0, 0.9, 0.3),
                &barrido(165.0, 330.0, 1.4, 0.25),
            ),
            0.0,
        ),
        (
            "golpe (exterior)",
            mezclar(
                &estallido(0.35, 0.1, 0.5, &mut azar),
                &barrido(180.0, 50.0, 0.4, 0.45),
            ),
            0.0,
        ),
        (
            "motor en reposo",
            ronroneo(120.0, 240, 24, 0.5),
            VOLUMEN_DEL_MOTOR_EN_REPOSO,
        ),
    ];
    let nuevos = [
        (
            "horno (bucle)",
            onda_del_horno(&mut azar),
            VOLUMEN_DEL_HORNO,
        ),
        ("alarma de expulsion", onda_de_la_alarma_de_expulsion(), 0.0),
        (
            "despresurizacion",
            onda_de_la_despresurizacion(&mut azar),
            0.0,
        ),
        ("golpe de aire", onda_del_golpe_de_aire(&mut azar), 0.0),
        ("crujido", onda_del_crujido(&mut azar), 0.0),
    ];
    for (nombre, onda, volumen) in aprobados.iter().chain(nuevos.iter()) {
        let medida = medir(onda, *volumen);
        println!(
            "{nombre:<22} rms {:>6.1} dBFS  pico {:>6.1} dBFS  dominante {:>6.0} Hz  graves<100Hz {:>4.0} %",
            medida.rms,
            medida.pico,
            medida.dominante,
            medida.graves * 100.0
        );
    }
    for (nombre, onda, volumen) in &nuevos {
        let medida = medir(onda, *volumen);
        assert!(medida.pico <= 0.0, "{nombre}");
        assert!((-26.0..=-10.0).contains(&medida.rms), "{nombre}");
        assert!(medida.dominante >= 100.0, "{nombre}");
        assert!(medida.graves < 0.35, "{nombre}");
    }
    let secos = [
        ("laser", barrido(1500.0, 320.0, 0.14, 0.1)),
        ("teletipo", sonido_del_teletipo()),
        ("golpe", aprobados[1].1.clone()),
    ];
    let energia = |onda: &[f32]| onda.iter().map(|valor| valor * valor).sum::<f32>();
    for (nombre, seca) in secos {
        let eco = reverberar_metalico(&seca);
        let ganancia = 10.0 * (energia(&eco) / energia(&seca)).log10();
        let pico = medir(&eco, 0.0).pico;
        println!("{nombre:<10} energia con eco {ganancia:>+5.1} dB  pico {pico:>6.1} dBFS");
        assert!((0.5..4.5).contains(&ganancia), "{nombre}");
        assert!(pico <= 0.0, "{nombre}");
    }
}
