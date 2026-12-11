use glam::Vec2;

use super::fuga::{FugaInterior, REDUCCION_DEL_CHOQUE};

const LIMITE_SEGURO: Vec2 = Vec2::new(22.5, 14.0);
const MARGEN_DE_LA_VIGA: f32 = 3.2;
const FRENTE: f32 = 1.0;

impl FugaInterior {
    pub fn punto_seguro(&self, yo: Vec2, alcance: f32) -> Option<Vec2> {
        let viga = self
            .vigas
            .iter()
            .filter(|viga| viga.profundidad > alcance && viga.profundidad < FRENTE)
            .max_by(|una, otra| una.profundidad.total_cmp(&otra.profundidad))?;
        let medio = viga.plan.medio * REDUCCION_DEL_CHOQUE + Vec2::splat(MARGEN_DE_LA_VIGA);
        let menor = viga.plan.centro - medio;
        let mayor = viga.plan.centro + medio;
        let dentro = |punto: Vec2| punto.cmpgt(menor).all() && punto.cmplt(mayor).all();
        if !dentro(yo) {
            return Some(yo);
        }
        [
            Vec2::new(menor.x, yo.y),
            Vec2::new(mayor.x, yo.y),
            Vec2::new(yo.x, menor.y),
            Vec2::new(yo.x, mayor.y),
        ]
        .map(|salida| salida.clamp(-LIMITE_SEGURO, LIMITE_SEGURO))
        .into_iter()
        .filter(|salida| !dentro(*salida))
        .min_by(|una, otra| una.distance(yo).total_cmp(&otra.distance(yo)))
    }
}
