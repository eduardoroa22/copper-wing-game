use glam::Vec3;

use super::marco::Traslado;
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const MOTAS: usize = 90;
const MINIMO: Vec3 = Vec3::new(-42.0, -26.0, -92.0);
const MAXIMO: Vec3 = Vec3::new(42.0, 26.0, 8.0);
const RADIO: f32 = 0.11;
const COLOR: [f32; 4] = [0.9, 0.72, 0.36, 0.0];
const LARGO_DE_LA_ESTELA: f32 = 0.016;
const CERCANIA_INVISIBLE: f32 = 6.0;
const SEMILLA: u32 = 5150;

pub struct Polen {
    motas: Vec<Vec3>,
    densidad: f32,
}

impl Default for Polen {
    fn default() -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let motas = (0..MOTAS)
            .map(|_| {
                Vec3::new(
                    azar.entre(MINIMO.x, MAXIMO.x),
                    azar.entre(MINIMO.y, MAXIMO.y),
                    azar.entre(MINIMO.z, MAXIMO.z),
                )
            })
            .collect();
        Self {
            motas,
            densidad: 1.0,
        }
    }
}

impl Polen {
    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = densidad.clamp(0.2, 1.0);
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        let caja = MAXIMO - MINIMO;
        for mota in &mut self.motas {
            let lugar = traslado.fijo(*mota) - MINIMO;
            *mota = MINIMO + (lugar - caja * (lugar / caja).floor());
        }
    }

    pub fn brillos(&self, velocidad: f32, fuerza: f32) -> impl Iterator<Item = Resplandor> + '_ {
        let visibles = (self.motas.len() as f32 * self.densidad).round() as usize;
        self.motas.iter().take(visibles).map(move |mota| {
            let lejania = (-mota.z / -MINIMO.z).clamp(0.0, 1.0);
            let cerca = ((-mota.z - CERCANIA_INVISIBLE) / CERCANIA_INVISIBLE).clamp(0.0, 1.0);
            Resplandor::redondo(*mota, RADIO, COLOR)
                .alargado(Vec3::Z * velocidad * LARGO_DE_LA_ESTELA)
                .atenuado((1.0 - lejania) * cerca * fuerza)
        })
    }
}

#[cfg(test)]
mod pruebas {
    use glam::{Vec2, Vec3};

    use super::{MAXIMO, MINIMO, MOTAS, Polen};
    use crate::juego::arena::Marco;

    #[test]
    fn el_polen_rodea_siempre_a_la_nave() {
        let mut polen = Polen::default();
        let mut marco = Marco::default();
        for _ in 0..300 {
            let antes = marco;
            marco.guiniada += 0.03;
            marco.lugar += marco.rumbo() * 1.2;
            polen.trasladar(&marco.traslado_desde(&antes, Vec2::ZERO));
        }
        assert_eq!(polen.motas.len(), MOTAS);
        for mota in &polen.motas {
            assert!(mota.cmpge(MINIMO - Vec3::ONE).all() && mota.cmple(MAXIMO + Vec3::ONE).all());
        }
    }
}
