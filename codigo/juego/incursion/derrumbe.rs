use std::f32::consts::TAU;

use glam::Vec3;

use crate::motor::Resplandor;

const ESTALLIDOS: usize = 5;
const CICLO: f32 = 1.9;
const APARICION: f32 = -62.0;
const DESPEDIDA: f32 = 12.0;
const PARED: (f32, f32) = (25.0, 16.0);
const RADIO: (f32, f32) = (3.0, 17.0);
const COLOR_DEL_FUEGO: [f32; 4] = [1.7, 0.55, 0.1, 0.5];
const COLOR_DEL_HUMO: [f32; 4] = [0.16, 0.13, 0.12, 0.55];
const NUCLEO_DEL_FUEGO: [f32; 3] = [1.0, 0.88, 0.6];
const ENTRADA_SUAVE: f32 = 2.0;

pub fn estallidos_del_pasillo(tiempo: f32) -> impl Iterator<Item = Resplandor> {
    let entrada = (tiempo / ENTRADA_SUAVE).clamp(0.0, 1.0);
    (0..ESTALLIDOS).flat_map(move |indice| {
        let reloj = tiempo / CICLO + indice as f32 / ESTALLIDOS as f32;
        let edad = reloj.fract();
        let angulo = (indice as f32 * 0.618 + reloj.floor() * 0.37).fract() * TAU;
        let lugar = Vec3::new(
            angulo.cos() * PARED.0,
            angulo.sin() * PARED.1,
            APARICION + (DESPEDIDA - APARICION) * edad,
        );
        let radio = RADIO.0 + (RADIO.1 - RADIO.0) * edad.sqrt();
        let fuerza = (edad * 5.0).min(1.0) * (1.0 - edad * edad) * entrada;
        let fuego = Resplandor::redondo(lugar, radio, COLOR_DEL_FUEGO)
            .con_nucleo(NUCLEO_DEL_FUEGO, 0.18)
            .atenuado(fuerza);
        let humo = Resplandor::redondo(lugar * 1.06, radio * 1.4, COLOR_DEL_HUMO)
            .atenuado(edad * (1.0 - edad) * 2.5 * entrada);
        [humo, fuego]
    })
}

#[cfg(test)]
mod pruebas {
    use super::estallidos_del_pasillo;

    #[test]
    fn el_pasillo_estalla_en_las_paredes_y_deja_libre_el_centro() {
        for paso in 0..40 {
            for brillo in estallidos_del_pasillo(paso as f32 * 0.21) {
                assert!(brillo.centro.truncate().length() > 15.0);
                assert!(brillo.color.iter().all(|canal| *canal >= 0.0));
            }
        }
    }

    #[test]
    fn los_estallidos_empiezan_poco_a_poco() {
        let fuerza = |tiempo: f32| {
            estallidos_del_pasillo(tiempo)
                .map(|brillo| brillo.color[0])
                .sum::<f32>()
        };
        assert_eq!(fuerza(0.0), 0.0);
        assert!(fuerza(3.0) > fuerza(0.3));
    }
}
