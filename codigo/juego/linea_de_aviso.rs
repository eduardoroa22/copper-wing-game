use glam::Vec3;

use crate::motor::Resplandor;

const ROJO: [f32; 4] = [1.5, 0.1, 0.04, 0.55];
const TRAMO: f32 = 12.0;
const TRAMOS_MAXIMOS: usize = 18;

pub fn linea_de_aviso(desde: Vec3, hasta: Vec3, carga: f32) -> impl Iterator<Item = Resplandor> {
    let camino = hasta - desde;
    let rumbo = camino.normalize_or(Vec3::Z);
    let tramos = ((camino.length() / TRAMO) as usize).min(TRAMOS_MAXIMOS);
    (0..tramos).map(move |tramo| {
        let lugar = desde + rumbo * TRAMO * (tramo as f32 + 0.5);
        Resplandor::redondo(lugar, 0.45 + 0.5 * carga, ROJO)
            .alargado(rumbo * TRAMO * 0.5)
            .atenuado(0.3 + 0.6 * carga)
    })
}
