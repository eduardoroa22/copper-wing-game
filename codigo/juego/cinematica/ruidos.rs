use crate::utilidades::{Azar, FRECUENCIA_DE_MUESTREO, barrido, estallido, mezclar};

const SEMILLA_DEL_TELETIPO: u32 = 707;
const SEMILLA_DE_LA_LLAVE: u32 = 1919;
const DURACION_DEL_TECLAZO: f32 = 0.014;
const DURACION_DEL_DIENTE: f32 = 0.015;
const SEPARACION_DE_LOS_DIENTES: f32 = 0.04;
const DIENTES_DEL_TRINQUETE: usize = 3;

fn retrasar(onda: &[f32], segundos: f32) -> Vec<f32> {
    let silencio = (segundos * FRECUENCIA_DE_MUESTREO as f32) as usize;
    std::iter::repeat_n(0.0, silencio)
        .chain(onda.iter().copied())
        .collect()
}

pub fn sonido_del_teletipo() -> Vec<f32> {
    let mut azar = Azar::nuevo(SEMILLA_DEL_TELETIPO);
    mezclar(
        &barrido(2700.0, 2300.0, DURACION_DEL_TECLAZO, 0.11),
        &estallido(DURACION_DEL_TECLAZO, 0.85, 0.05, &mut azar),
    )
}

pub fn sonido_de_la_llave() -> Vec<f32> {
    let mut azar = Azar::nuevo(SEMILLA_DE_LA_LLAVE);
    let mut trinquete = Vec::new();
    for diente in 0..DIENTES_DEL_TRINQUETE {
        let tono = 2400.0 - 150.0 * diente as f32;
        let golpe = mezclar(
            &barrido(tono, tono * 0.85, DURACION_DEL_DIENTE, 0.22),
            &estallido(DURACION_DEL_DIENTE, 0.75, 0.14, &mut azar),
        );
        let golpe = retrasar(&golpe, diente as f32 * SEPARACION_DE_LOS_DIENTES);
        trinquete = mezclar(&trinquete, &golpe);
    }
    trinquete
}

#[cfg(test)]
mod pruebas {
    use super::{retrasar, sonido_de_la_llave, sonido_del_teletipo};
    use crate::utilidades::FRECUENCIA_DE_MUESTREO;

    #[test]
    fn retrasar_antepone_silencio() {
        let onda = retrasar(&[0.5], 2.0 / FRECUENCIA_DE_MUESTREO as f32);
        assert_eq!(onda, vec![0.0, 0.0, 0.5]);
    }

    #[test]
    fn el_teletipo_es_un_clic_corto_y_la_llave_un_trinquete() {
        let teletipo = sonido_del_teletipo();
        let llave = sonido_de_la_llave();
        assert!(teletipo.len() < FRECUENCIA_DE_MUESTREO as usize / 50);
        assert!(llave.len() > FRECUENCIA_DE_MUESTREO as usize / 20);
        for onda in [&teletipo, &llave] {
            assert!(onda.iter().all(|valor| valor.abs() <= 1.0));
            assert!(onda.iter().any(|valor| valor.abs() > 0.02));
        }
    }
}
