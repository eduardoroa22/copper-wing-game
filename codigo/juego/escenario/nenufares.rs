use std::f32::consts::TAU;

use glam::Vec3;

use crate::motor::{DatosModelo, Moldeador, Tinte};
use crate::utilidades::Azar;

const HOJAS: [Tinte; 3] = [
    Tinte::mate([74, 138, 78]),
    Tinte::mate([98, 160, 84]),
    Tinte::mate([58, 116, 76]),
];
const PETALO: Tinte = Tinte::mate([248, 186, 190]);
const CORAZON: Tinte = Tinte::mate([250, 208, 96]);
const HOJAS_POR_MATA: usize = 9;
const LADOS: usize = 9;
const PETALOS: usize = 7;
const RADIO_DE_LA_MATA: f32 = 11.0;
const SEMILLA: u32 = 808;

pub fn mata_de_nenufares() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let mut azar = Azar::nuevo(SEMILLA);
    for indice in 0..HOJAS_POR_MATA {
        let giro = indice as f32 * 2.4;
        let distancia = RADIO_DE_LA_MATA * (indice as f32 / HOJAS_POR_MATA as f32).sqrt();
        let centro = Vec3::new(
            giro.cos() * distancia,
            0.12 + azar.entre(0.0, 0.1),
            giro.sin() * distancia,
        );
        let radio = azar.entre(1.6, 3.1);
        let tinte = HOJAS[azar.indice(HOJAS.len())];
        for lado in 0..LADOS - 1 {
            let borde = |paso: usize| {
                let angulo = giro + paso as f32 / LADOS as f32 * TAU;
                centro + Vec3::new(angulo.cos(), 0.04, angulo.sin()) * radio
            };
            let cara = [centro, borde(lado), borde(lado + 1)];
            moldeador.triangulo(tinte, cara, centro - Vec3::Y);
        }
        if indice % 4 == 1 {
            florecer(&mut moldeador, centro + Vec3::Y * 0.2);
        }
    }
    moldeador.terminar()
}

fn florecer(moldeador: &mut Moldeador, centro: Vec3) {
    for petalo in 0..PETALOS {
        let angulo = petalo as f32 / PETALOS as f32 * TAU;
        let rumbo = Vec3::new(angulo.cos(), 0.0, angulo.sin());
        let lado = Vec3::new(-rumbo.z, 0.0, rumbo.x) * 0.5;
        let punta = centro + rumbo * 1.5 + Vec3::Y * 1.1;
        let medio = centro + rumbo * 0.8 + Vec3::Y * 0.25;
        let interior = centro + rumbo * 2.0 - Vec3::Y;
        moldeador.triangulo(PETALO, [centro, medio - lado, punta], interior);
        moldeador.triangulo(PETALO, [centro, medio + lado, punta], interior);
    }
    moldeador.caja(
        CORAZON,
        centro + Vec3::Y * 0.4,
        Vec3::new(0.6, 0.5, 0.6),
        glam::Quat::IDENTITY,
    );
}

#[cfg(test)]
mod pruebas {
    use super::mata_de_nenufares;

    #[test]
    fn la_mata_flota_plana_y_es_ligera() {
        let modelo = mata_de_nenufares();
        assert!(modelo.piezas[0].indices.len() / 3 < 160);
        for vertice in &modelo.piezas[0].vertices {
            assert!((0.0..2.0).contains(&vertice.posicion[1]));
        }
    }
}
