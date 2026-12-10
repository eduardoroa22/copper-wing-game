use std::time::Instant;

const DELTA_MAXIMO: f32 = 0.05;

pub struct Reloj {
    ultimo_cuadro: Instant,
}

impl Reloj {
    pub fn nuevo() -> Self {
        Self {
            ultimo_cuadro: Instant::now(),
        }
    }

    pub fn marcar_cuadro(&mut self) -> f32 {
        let ahora = Instant::now();
        let delta = ahora.duration_since(self.ultimo_cuadro).as_secs_f32();
        self.ultimo_cuadro = ahora;
        delta.min(DELTA_MAXIMO)
    }
}
