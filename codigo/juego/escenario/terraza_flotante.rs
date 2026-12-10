use glam::{Mat4, Quat, Vec3};

const ANCHO_EN_EL_MODELO: f32 = 0.76;
const SUELO_EN_EL_MODELO: f32 = 0.345;

pub fn forma_de_la_terraza(suelo: Vec3, ancho: f32, estiramiento: f32, giro: f32) -> Mat4 {
    let escala = ancho / ANCHO_EN_EL_MODELO;
    let alto = escala * estiramiento;
    let centro = suelo - Vec3::Y * SUELO_EN_EL_MODELO * alto;
    Mat4::from_scale_rotation_translation(
        Vec3::new(escala, alto, escala),
        Quat::from_rotation_y(giro),
        centro,
    )
}

#[cfg(test)]
mod pruebas {
    use super::{SUELO_EN_EL_MODELO, forma_de_la_terraza};
    use glam::Vec3;

    #[test]
    fn el_suelo_de_la_terraza_queda_en_el_punto_pedido() {
        let suelo = Vec3::new(4.0, -27.0, -100.0);
        let forma = forma_de_la_terraza(suelo, 36.0, 0.8, 1.0);
        let cima = forma.transform_point3(Vec3::Y * SUELO_EN_EL_MODELO);
        assert!(cima.distance(suelo) < 0.01);
    }
}
