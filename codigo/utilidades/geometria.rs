use glam::Vec3;

pub fn punto_mas_cercano_del_segmento(punto: Vec3, inicio: Vec3, fin: Vec3) -> Vec3 {
    let tramo = fin - inicio;
    let largo_al_cuadrado = tramo.length_squared();
    if largo_al_cuadrado <= f32::EPSILON {
        return inicio;
    }
    let avance = ((punto - inicio).dot(tramo) / largo_al_cuadrado).clamp(0.0, 1.0);
    inicio + tramo * avance
}

#[cfg(test)]
mod pruebas {
    use super::punto_mas_cercano_del_segmento;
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
}
