pub fn factor_de_suavizado(rapidez: f32, delta: f32) -> f32 {
    1.0 - (-rapidez * delta).exp()
}

pub fn avance_entre(tiempo: f32, inicio: f32, fin: f32) -> f32 {
    let lineal = ((tiempo - inicio) / (fin - inicio)).clamp(0.0, 1.0);
    lineal * lineal * (3.0 - 2.0 * lineal)
}

#[cfg(test)]
mod pruebas {
    use super::{avance_entre, factor_de_suavizado};

    #[test]
    fn el_avance_va_de_cero_a_uno_sin_pasarse() {
        assert_eq!(avance_entre(1.0, 2.0, 4.0), 0.0);
        assert_eq!(avance_entre(3.0, 2.0, 4.0), 0.5);
        assert_eq!(avance_entre(9.0, 2.0, 4.0), 1.0);
    }

    #[test]
    fn sin_tiempo_no_avanza() {
        assert_eq!(factor_de_suavizado(5.0, 0.0), 0.0);
    }

    #[test]
    fn con_mucho_tiempo_llega_al_objetivo() {
        assert!(factor_de_suavizado(5.0, 10.0) > 0.999);
    }
}
