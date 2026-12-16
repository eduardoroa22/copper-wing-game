use glam::{Quat, Vec3};

pub fn punto_mas_cercano_del_segmento(punto: Vec3, inicio: Vec3, fin: Vec3) -> Vec3 {
    let tramo = fin - inicio;
    let largo_al_cuadrado = tramo.length_squared();
    if largo_al_cuadrado <= f32::EPSILON {
        return inicio;
    }
    let avance = ((punto - inicio).dot(tramo) / largo_al_cuadrado).clamp(0.0, 1.0);
    inicio + tramo * avance
}

pub fn girar_hacia(actual: Vec3, deseado: Vec3, paso: f32) -> Vec3 {
    let actual = actual.normalize_or(Vec3::NEG_Z);
    let deseado = deseado.normalize_or(actual);
    let angulo = actual.angle_between(deseado);
    if angulo <= f32::EPSILON {
        return actual;
    }
    let eje = actual.cross(deseado).normalize_or(Vec3::Y);
    Quat::from_axis_angle(eje, paso.min(angulo)) * actual
}

#[cfg(test)]
mod pruebas {
    use super::{girar_hacia, punto_mas_cercano_del_segmento};
    use glam::Vec3;

    #[test]
    fn un_punto_al_lado_cae_dentro_del_segmento() {
        let cercano =
            punto_mas_cercano_del_segmento(Vec3::new(1.0, 3.0, 0.0), Vec3::ZERO, Vec3::X * 4.0);
        assert_eq!(cercano, Vec3::X);
    }

    #[test]
    fn un_punto_mas_alla_del_final_cae_en_el_extremo() {
        let cercano = punto_mas_cercano_del_segmento(Vec3::X * 9.0, Vec3::ZERO, Vec3::X * 4.0);
        assert_eq!(cercano, Vec3::X * 4.0);
    }

    #[test]
    fn un_segmento_sin_largo_devuelve_su_inicio() {
        let cercano = punto_mas_cercano_del_segmento(Vec3::Y, Vec3::ONE, Vec3::ONE);
        assert_eq!(cercano, Vec3::ONE);
    }

    #[test]
    fn girar_hacia_no_se_pasa_del_rumbo_deseado() {
        let a_medias = girar_hacia(Vec3::NEG_Z, Vec3::X, 0.5);
        assert!((a_medias.angle_between(Vec3::NEG_Z) - 0.5).abs() < 1e-3);
        assert!(girar_hacia(Vec3::NEG_Z, Vec3::X, 9.0).abs_diff_eq(Vec3::X, 1e-3));
        let media_vuelta = girar_hacia(Vec3::NEG_Z, Vec3::Z, 0.5);
        assert!(media_vuelta.is_finite() && media_vuelta.dot(Vec3::NEG_Z) < 0.99);
    }
}
