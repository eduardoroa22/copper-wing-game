use glam::{Mat4, Quat, Vec3};

const TAMANIO: f32 = 17.0;
const PIE: f32 = -0.5;
const CABEZA: Vec3 = Vec3::new(0.0, 0.32, -0.06);
const BALIZA: Vec3 = Vec3::new(0.0, 0.49, -0.12);
const BOCA_DEL_CANION: Vec3 = Vec3::new(0.03, 0.33, 0.23);
pub const ALTURA_DE_LA_CABEZA: f32 = (CABEZA.y - PIE) * TAMANIO;
pub const RADIO_DE_LA_CABEZA: f32 = 0.15 * TAMANIO;

pub fn forma_del_espantapajaros(cabeza: Vec3, rumbo: f32) -> Mat4 {
    let giro = Quat::from_rotation_y(rumbo);
    Mat4::from_scale_rotation_translation(
        Vec3::splat(TAMANIO),
        giro,
        punto_del_modelo(cabeza, giro, Vec3::ZERO),
    )
}

pub fn baliza_del_espantapajaros(cabeza: Vec3, rumbo: f32) -> Vec3 {
    punto_del_modelo(cabeza, Quat::from_rotation_y(rumbo), BALIZA)
}

pub fn boca_del_espantapajaros(cabeza: Vec3, rumbo: f32) -> Vec3 {
    punto_del_modelo(cabeza, Quat::from_rotation_y(rumbo), BOCA_DEL_CANION)
}

fn punto_del_modelo(cabeza: Vec3, giro: Quat, punto: Vec3) -> Vec3 {
    cabeza + giro * ((punto - CABEZA) * TAMANIO)
}

#[cfg(test)]
mod pruebas {
    use super::{
        ALTURA_DE_LA_CABEZA, baliza_del_espantapajaros, boca_del_espantapajaros,
        forma_del_espantapajaros,
    };
    use glam::Vec3;

    #[test]
    fn el_pie_toca_el_suelo_y_el_canion_mira_hacia_el_rumbo() {
        let cabeza = Vec3::Y * ALTURA_DE_LA_CABEZA;
        let pie = forma_del_espantapajaros(cabeza, 0.0).transform_point3(Vec3::NEG_Y * 0.5);
        assert!(pie.y.abs() < 0.01);
        assert!(baliza_del_espantapajaros(cabeza, 0.0).y > cabeza.y);
        let hacia_la_derecha = std::f32::consts::FRAC_PI_2;
        assert!(boca_del_espantapajaros(cabeza, hacia_la_derecha).x > cabeza.x + 2.0);
    }
}
