const SEMILLA_DE_RESPALDO: u32 = 0x9E37_79B9;
const VALORES_POSIBLES: f32 = 16_777_216.0;

pub struct Azar {
    estado: u32,
}

impl Azar {
    pub fn nuevo(semilla: u32) -> Self {
        let estado = if semilla == 0 {
            SEMILLA_DE_RESPALDO
        } else {
            semilla
        };
        Self { estado }
    }

    pub fn fraccion(&mut self) -> f32 {
        self.estado ^= self.estado << 13;
        self.estado ^= self.estado >> 17;
        self.estado ^= self.estado << 5;
        (self.estado >> 8) as f32 / VALORES_POSIBLES
    }

    pub fn entre(&mut self, minimo: f32, maximo: f32) -> f32 {
        minimo + (maximo - minimo) * self.fraccion()
    }

    pub fn signo(&mut self) -> f32 {
        if self.fraccion() < 0.5 { -1.0 } else { 1.0 }
    }
}

#[cfg(test)]
mod pruebas {
    use super::Azar;

    #[test]
    fn respeta_los_limites() {
        let mut azar = Azar::nuevo(7);
        for _ in 0..1000 {
            let valor = azar.entre(-2.0, 3.0);
            assert!((-2.0..3.0).contains(&valor));
        }
    }

    #[test]
    fn la_misma_semilla_repite_la_secuencia() {
        let mut primero = Azar::nuevo(42);
        let mut segundo = Azar::nuevo(42);
        assert_eq!(primero.fraccion(), segundo.fraccion());
    }
}
