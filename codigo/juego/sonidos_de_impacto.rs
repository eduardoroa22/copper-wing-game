use crate::utilidades::{Azar, barrido, estallido, mezclar};

pub fn onda_del_impacto_en_enemigo(azar: &mut Azar) -> Vec<f32> {
    mezclar(
        &barrido(560.0, 170.0, 0.06, 0.24),
        &estallido(0.02, 0.85, 0.16, azar),
    )
}

pub fn onda_del_impacto_en_jefe(azar: &mut Azar) -> Vec<f32> {
    mezclar(
        &mezclar(
            &barrido(820.0, 300.0, 0.08, 0.2),
            &barrido(190.0, 90.0, 0.1, 0.16),
        ),
        &estallido(0.03, 0.75, 0.14, azar),
    )
}

pub fn onda_de_la_explosion(azar: &mut Azar) -> Vec<f32> {
    mezclar(
        &mezclar(
            &estallido(0.45, 0.15, 0.32, azar),
            &barrido(300.0, 70.0, 0.35, 0.25),
        ),
        &estallido(0.04, 0.9, 0.22, azar),
    )
}

#[cfg(test)]
mod pruebas {
    use super::{onda_de_la_explosion, onda_del_impacto_en_enemigo, onda_del_impacto_en_jefe};
    use crate::utilidades::{Azar, FRECUENCIA_DE_MUESTREO};

    fn rms(onda: &[f32]) -> f32 {
        (onda.iter().map(|valor| valor * valor).sum::<f32>() / onda.len().max(1) as f32).sqrt()
    }

    fn pico(onda: &[f32]) -> f32 {
        onda.iter().fold(0.0, |mayor, valor| mayor.max(valor.abs()))
    }

    fn segundos(onda: &[f32]) -> f32 {
        onda.len() as f32 / FRECUENCIA_DE_MUESTREO as f32
    }

    #[test]
    fn los_impactos_son_secos_y_se_oyen_sin_saturar() {
        let mut azar = Azar::nuevo(404);
        let enemigo = onda_del_impacto_en_enemigo(&mut azar);
        let jefe = onda_del_impacto_en_jefe(&mut azar);
        for onda in [&enemigo, &jefe] {
            println!("rms {:.3} pico {:.3}", rms(onda), pico(onda));
            assert!(segundos(onda) <= 0.1);
            assert!((0.03..0.14).contains(&rms(onda)));
            assert!(pico(onda) < 0.6);
        }
    }

    #[test]
    fn el_golpe_de_la_explosion_esta_al_principio() {
        let onda = onda_de_la_explosion(&mut Azar::nuevo(404));
        println!("explosion rms {:.3} pico {:.3}", rms(&onda), pico(&onda));
        let corte = (0.06 * FRECUENCIA_DE_MUESTREO as f32) as usize;
        assert!(rms(&onda[..corte]) > 2.0 * rms(&onda[corte..]));
        assert!(pico(&onda) < 1.0);
    }
}
