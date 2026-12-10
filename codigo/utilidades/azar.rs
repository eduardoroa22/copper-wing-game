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

    pub fn indice(&mut self, cantidad: usize) -> usize {
        ((self.fraccion() * cantidad as f32) as usize).min(cantidad.saturating_sub(1))
    }

    pub fn entre(&mut self, minimo: f32, maximo: f32) -> f32 {
        minimo + (maximo - minimo) * self.fraccion()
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
