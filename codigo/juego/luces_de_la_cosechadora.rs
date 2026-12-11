use glam::{Mat4, Vec3};

use crate::motor::Resplandor;

const OJOS: [Vec3; 2] = [Vec3::new(-0.07, 0.05, 0.47), Vec3::new(0.07, 0.05, 0.47)];
const BALIZAS: [Vec3; 2] = [Vec3::new(-0.152, 0.07, 0.3), Vec3::new(0.152, 0.07, 0.3)];
const RADIO_DEL_OJO: f32 = 0.032;
const RADIO_DE_LA_BALIZA: f32 = 0.014;
const COLOR_DEL_OJO: [f32; 4] = [1.6, 0.1, 0.05, 0.75];
const NUCLEO_DEL_OJO: [f32; 3] = [1.0, 0.82, 0.7];
const TAMANIO_DEL_NUCLEO: f32 = 0.32;
const COLOR_DE_LA_BALIZA: [f32; 4] = [1.5, 0.12, 0.05, 0.6];
const CICLO_DE_LA_BALIZA: f32 = 1.2;
const ENCENDIDO_DE_LA_BALIZA: f32 = 0.25;
const ALCANCE_DE_LA_NIEBLA: f32 = 470.0;
const TRANSPARENCIA_MINIMA: f32 = 0.25;

pub fn luces_de_la_cosechadora(forma: Mat4, tiempo: f32, camara: Vec3) -> Vec<Resplandor> {
    let tamanio = forma.x_axis.truncate().length();
    let ojos = OJOS.iter().map(|ojo| {
        Resplandor::redondo(
            forma.transform_point3(*ojo),
            RADIO_DEL_OJO * tamanio,
            COLOR_DEL_OJO,
        )
        .con_nucleo(NUCLEO_DEL_OJO, TAMANIO_DEL_NUCLEO)
    });
    let balizas = BALIZAS
        .iter()
        .enumerate()
        .filter(|(indice, _)| baliza_encendida(tiempo, *indice))
        .map(|(_, baliza)| {
            Resplandor::redondo(
                forma.transform_point3(*baliza),
                RADIO_DE_LA_BALIZA * tamanio,
                COLOR_DE_LA_BALIZA,
            )
        });
    ojos.chain(balizas)
        .map(|luz| compensar_la_niebla(luz, camara))
        .collect()
}

fn baliza_encendida(tiempo: f32, indice: usize) -> bool {
    let desfase = indice as f32 * CICLO_DE_LA_BALIZA * 0.5;
    (tiempo + desfase) % CICLO_DE_LA_BALIZA < ENCENDIDO_DE_LA_BALIZA
}

fn compensar_la_niebla(luz: Resplandor, camara: Vec3) -> Resplandor {
    let lejania = (luz.centro.distance(camara) / ALCANCE_DE_LA_NIEBLA).min(1.0);
    let transparencia = (1.0 - lejania * lejania).max(TRANSPARENCIA_MINIMA);
    let [rojo, verde, azul, cobertura] = luz.color;
    Resplandor {
        color: [
            rojo / transparencia,
            verde / transparencia,
            azul / transparencia,
            (cobertura / transparencia).min(1.0),
        ],
        ..luz
    }
}

#[cfg(test)]
mod pruebas {
    use super::luces_de_la_cosechadora;
    use glam::{Mat4, Vec3};

    #[test]
    fn los_ojos_rojos_brillan_mas_cuanto_mas_lejos_estan() {
        let cerca = Mat4::from_scale_rotation_translation(
            Vec3::splat(150.0),
            Default::default(),
            Vec3::NEG_Z * 165.0,
        );
        let lejos = Mat4::from_scale_rotation_translation(
            Vec3::splat(215.0),
            Default::default(),
            Vec3::NEG_Z * 300.0,
        );
        let ojos_cerca = luces_de_la_cosechadora(cerca, 0.5, Vec3::ZERO);
        let ojos_lejos = luces_de_la_cosechadora(lejos, 0.5, Vec3::ZERO);
        assert_eq!(ojos_cerca.len(), 2);
        assert!(ojos_lejos[0].color[0] > ojos_cerca[0].color[0]);
        assert!(ojos_lejos[0].radio > ojos_cerca[0].radio);
        assert_eq!(luces_de_la_cosechadora(cerca, 0.1, Vec3::ZERO).len(), 3);
    }
}
