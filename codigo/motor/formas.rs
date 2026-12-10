use glam::Vec3;

use super::malla::Vertice;
use super::modelo::{DatosModelo, DatosPieza};
use crate::utilidades::ImagenColor;

const CARAS_DE_LA_CAJA: [(Vec3, Vec3, Vec3); 6] = [
    (Vec3::X, Vec3::Y, Vec3::Z),
    (Vec3::NEG_X, Vec3::Z, Vec3::Y),
    (Vec3::Y, Vec3::Z, Vec3::X),
    (Vec3::NEG_Y, Vec3::X, Vec3::Z),
    (Vec3::Z, Vec3::X, Vec3::Y),
    (Vec3::NEG_Z, Vec3::Y, Vec3::X),
];
const ESQUINAS: [(f32, f32); 4] = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
const TRIANGULOS_DE_UNA_CARA: [u32; 6] = [0, 1, 2, 0, 2, 3];

pub fn caja(imagen: ImagenColor) -> DatosModelo {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for (normal, horizontal, vertical) in CARAS_DE_LA_CAJA {
        let primero = vertices.len() as u32;
        indices.extend(TRIANGULOS_DE_UNA_CARA.map(|indice| primero + indice));
        for (paso_horizontal, paso_vertical) in ESQUINAS {
            let posicion = normal * 0.5 + horizontal * paso_horizontal + vertical * paso_vertical;
            vertices.push(Vertice {
                posicion: posicion.to_array(),
                normal: normal.to_array(),
                coordenada: [0.5, 0.5],
            });
        }
    }
    DatosModelo {
        piezas: vec![DatosPieza {
            vertices,
            indices,
            imagen,
        }],
    }
}

#[cfg(test)]
mod pruebas {
    use super::caja;
    use crate::utilidades::ImagenColor;
    use glam::Vec3;

    #[test]
    fn la_caja_mira_hacia_afuera() {
        let modelo = caja(ImagenColor::lisa([255; 4]));
        let pieza = &modelo.piezas[0];
        assert_eq!(pieza.vertices.len(), 24);
        for triangulo in pieza.indices.chunks(3) {
            let esquina = |indice: u32| Vec3::from(pieza.vertices[indice as usize].posicion);
            let (a, b, c) = (
                esquina(triangulo[0]),
                esquina(triangulo[1]),
                esquina(triangulo[2]),
            );
            let normal = Vec3::from(pieza.vertices[triangulo[0] as usize].normal);
            assert!((b - a).cross(c - a).dot(normal) > 0.0);
        }
    }
}
