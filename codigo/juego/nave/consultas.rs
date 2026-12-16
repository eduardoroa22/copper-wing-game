use super::{Nave, TIEMPO_INVULNERABLE};

const MARGEN_DE_AVISO: f32 = 7.0;
const RITMO_DE_PULSO: f32 = 14.0;
const PULSO_MINIMO: f32 = 0.35;

impl Nave {
    pub fn marca_del_golpe(&self) -> f32 {
        if self.esta_derribada() || self.tiempo_invulnerable <= 0.0 {
            return 0.0;
        }
        let restante = self.tiempo_invulnerable / TIEMPO_INVULNERABLE;
        let transcurrido = TIEMPO_INVULNERABLE - self.tiempo_invulnerable;
        let pulso = 0.5 + 0.5 * (transcurrido * RITMO_DE_PULSO).cos();
        restante * (PULSO_MINIMO + (1.0 - PULSO_MINIMO) * pulso)
    }

    pub fn avisos_de_borde(&self) -> [f32; 4] {
        [
            aviso_de_borde(-self.posicion.x, self.limite.x),
            aviso_de_borde(self.posicion.x, self.limite.x),
            aviso_de_borde(self.posicion.y, self.limite.y),
            aviso_de_borde(-self.posicion.y, self.limite.y),
        ]
    }
}

fn aviso_de_borde(coordenada: f32, limite: f32) -> f32 {
    ((coordenada - (limite - MARGEN_DE_AVISO)) / (MARGEN_DE_AVISO * 2.0)).clamp(0.0, 1.0)
}
