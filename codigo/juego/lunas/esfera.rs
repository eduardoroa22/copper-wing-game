use glam::Vec3;

use crate::motor::{DatosModelo, Moldeador, Tinte};

const AUREO: f32 = std::f32::consts::GOLDEN_RATIO;
const CARAS_DEL_ICOSAEDRO: [[usize; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

pub struct Piel {
    pub divisiones: u32,
    pub relieve: fn(Vec3) -> f32,
    pub tinte: fn(Vec3) -> Tinte,
}

fn vertices_del_icosaedro() -> [Vec3; 12] {
    [
        Vec3::new(-1.0, AUREO, 0.0),
        Vec3::new(1.0, AUREO, 0.0),
        Vec3::new(-1.0, -AUREO, 0.0),
        Vec3::new(1.0, -AUREO, 0.0),
        Vec3::new(0.0, -1.0, AUREO),
        Vec3::new(0.0, 1.0, AUREO),
        Vec3::new(0.0, -1.0, -AUREO),
        Vec3::new(0.0, 1.0, -AUREO),
        Vec3::new(AUREO, 0.0, -1.0),
        Vec3::new(AUREO, 0.0, 1.0),
        Vec3::new(-AUREO, 0.0, -1.0),
        Vec3::new(-AUREO, 0.0, 1.0),
    ]
    .map(Vec3::normalize)
}

fn partir([a, b, c]: [Vec3; 3]) -> [[Vec3; 3]; 4] {
    let medio = |uno: Vec3, otro: Vec3| uno.midpoint(otro).normalize();
    let (ab, bc, ca) = (medio(a, b), medio(b, c), medio(c, a));
    [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
}

pub fn modelar(piel: &Piel) -> DatosModelo {
    let vertices = vertices_del_icosaedro();
    let mut caras: Vec<[Vec3; 3]> = CARAS_DEL_ICOSAEDRO
        .iter()
        .map(|cara| cara.map(|indice| vertices[indice]))
        .collect();
    for _ in 0..piel.divisiones {
        caras = caras.into_iter().flat_map(partir).collect();
    }
    let mut moldeador = Moldeador::nuevo();
    for cara in caras {
        let centro = (cara[0] + cara[1] + cara[2]).normalize();
        let esquinas = cara.map(|punto| punto * (piel.relieve)(punto));
        moldeador.triangulo((piel.tinte)(centro), esquinas, Vec3::ZERO);
    }
    moldeador.terminar()
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::{Piel, modelar};
    use crate::motor::Tinte;

    #[test]
    fn la_esfera_mira_hacia_afuera_y_guarda_su_relieve() {
        let modelo = modelar(&Piel {
            divisiones: 2,
            relieve: |_| 1.1,
            tinte: |_| Tinte::mate([10, 20, 30]),
        });
        let vertices = &modelo.piezas[0].vertices;
        assert_eq!(vertices.len(), 20 * 16 * 3);
        for triangulo in vertices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|indice| Vec3::from(triangulo[indice].posicion));
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
            assert!((a.length() - 1.1).abs() < 1e-4);
        }
    }
}
