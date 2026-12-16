use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};

use super::malla::Vertice;
use super::modelo::DatosModelo;
use crate::utilidades::ImagenColor;

const CARAS_DE_LA_CAJA: [(Vec3, Vec3, Vec3); 6] = [
    (Vec3::X, Vec3::Z, Vec3::Y),
    (Vec3::NEG_X, Vec3::Z, Vec3::Y),
    (Vec3::Y, Vec3::X, Vec3::Z),
    (Vec3::NEG_Y, Vec3::X, Vec3::Z),
    (Vec3::Z, Vec3::X, Vec3::Y),
    (Vec3::NEG_Z, Vec3::X, Vec3::Y),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Retal {
    desde: Vec2,
    hasta: Vec2,
}

impl Retal {
    pub const fn nuevo(desde: Vec2, hasta: Vec2) -> Self {
        Self { desde, hasta }
    }

    pub fn parte(self, desde: Vec2, hasta: Vec2) -> Self {
        let tamanio = self.hasta - self.desde;
        Self {
            desde: self.desde + tamanio * desde,
            hasta: self.desde + tamanio * hasta,
        }
    }

    fn punto(self, avance: Vec2) -> Vec2 {
        self.desde + (self.hasta - self.desde) * avance
    }
}

#[derive(Default)]
pub struct Revestidor {
    vertices: Vec<Vertice>,
}

impl Revestidor {
    pub fn nuevo() -> Self {
        Self::default()
    }

    pub fn cara(&mut self, retal: Retal, esquinas: [Vec3; 4], interior: Vec3) {
        let [a, b, c, d] = esquinas;
        let coordenadas = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(|punto| retal.punto(punto));
        let normal = (b - a).cross(d - a).normalize_or(Vec3::Y);
        let centro = (a + b + c + d) / 4.0;
        let mira_hacia_afuera = normal.dot(centro - interior) >= 0.0;
        let (normal, orden) = if mira_hacia_afuera {
            (normal, [0, 1, 2, 0, 2, 3])
        } else {
            (-normal, [0, 2, 1, 0, 3, 2])
        };
        self.vertices
            .extend(orden.into_iter().map(|indice: usize| Vertice {
                posicion: esquinas[indice].to_array(),
                normal: normal.to_array(),
                coordenada: coordenadas[indice].to_array(),
            }));
    }

    pub fn caja(&mut self, retal: Retal, centro: Vec3, tamanio: Vec3, giro: Quat) {
        for (normal, uno, otro) in CARAS_DE_LA_CAJA {
            let (largo, corto) = if (uno * tamanio).length() >= (otro * tamanio).length() {
                (uno, otro)
            } else {
                (otro, uno)
            };
            let esquina =
                |a: f32, b: f32| centro + giro * ((normal + largo * a + corto * b) * tamanio * 0.5);
            let esquinas = [
                esquina(-1.0, -1.0),
                esquina(1.0, -1.0),
                esquina(1.0, 1.0),
                esquina(-1.0, 1.0),
            ];
            self.cara(retal, esquinas, centro);
        }
    }

    pub fn tubo(&mut self, retal: Retal, desde: Vec3, hasta: Vec3, radio: f32, lados: usize) {
        let eje = (hasta - desde).normalize_or(Vec3::Z);
        let ancho = eje.any_orthonormal_vector();
        let alto = eje.cross(ancho);
        let borde = |centro: Vec3, lado: usize| {
            let (seno, coseno) = (lado as f32 / lados as f32 * TAU).sin_cos();
            centro + (ancho * coseno + alto * seno) * radio
        };
        let medio = desde.midpoint(hasta);
        for lado in 0..lados {
            let franja = retal.parte(
                Vec2::new(0.0, lado as f32 / lados as f32),
                Vec2::new(1.0, (lado + 1) as f32 / lados as f32),
            );
            let esquinas = [
                borde(desde, lado),
                borde(hasta, lado),
                borde(hasta, lado + 1),
                borde(desde, lado + 1),
            ];
            self.cara(franja, esquinas, medio);
        }
    }

    pub fn terminar(self) -> DatosModelo {
        let indices = (0..self.vertices.len() as u32).collect();
        DatosModelo::de_una_pieza(self.vertices, indices, ImagenColor::lisa([u8::MAX; 4]))
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Retal, Revestidor};
    use glam::{Quat, Vec2, Vec3};

    const RETAL: Retal = Retal::nuevo(Vec2::new(0.25, 0.5), Vec2::new(0.5, 1.0));

    #[test]
    fn la_caja_revestida_mira_hacia_afuera_y_no_sale_de_su_retal() {
        let centro = Vec3::new(3.0, 1.0, -2.0);
        let mut revestidor = Revestidor::nuevo();
        revestidor.caja(
            RETAL,
            centro,
            Vec3::new(4.0, 0.5, 1.0),
            Quat::from_rotation_y(0.6),
        );
        let modelo = revestidor.terminar();
        let vertices = &modelo.piezas[0].vertices;
        assert_eq!(vertices.len(), 36);
        for triangulo in vertices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|indice| Vec3::from(triangulo[indice].posicion));
            let normal = Vec3::from(triangulo[0].normal);
            assert!(normal.dot((a + b + c) / 3.0 - centro) > 0.0);
            assert!((b - a).cross(c - a).dot(normal) > 0.0);
            for vertice in triangulo {
                let [columna, fila] = vertice.coordenada;
                assert!((0.25..=0.5).contains(&columna) && (0.5..=1.0).contains(&fila));
            }
        }
    }

    #[test]
    fn el_tubo_guarda_su_radio_y_su_largo() {
        let mut revestidor = Revestidor::nuevo();
        revestidor.tubo(RETAL, Vec3::ZERO, Vec3::Z * 14.0, 0.7, 6);
        let modelo = revestidor.terminar();
        for vertice in &modelo.piezas[0].vertices {
            let [x, y, z] = vertice.posicion;
            assert!((Vec2::new(x, y).length() - 0.7).abs() < 1e-4);
            assert!((-1e-4..=14.001).contains(&z));
        }
    }
}
