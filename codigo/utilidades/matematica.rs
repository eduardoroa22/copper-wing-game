pub fn factor_de_suavizado(rapidez: f32, delta: f32) -> f32 {
    1.0 - (-rapidez * delta).exp()
}

#[cfg(test)]
mod pruebas {
    use super::factor_de_suavizado;

    #[test]
    fn sin_tiempo_no_avanza() {
        assert_eq!(factor_de_suavizado(5.0, 0.0), 0.0);
    }

    #[test]
    fn con_mucho_tiempo_llega_al_objetivo() {
        assert!(factor_de_suavizado(5.0, 10.0) > 0.999);
    }
}
