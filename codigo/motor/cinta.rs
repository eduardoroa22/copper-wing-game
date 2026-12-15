use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PuntoDeCinta {
    pub lugar: Vec3,
    pub ancho: f32,
    pub color: [f32; 4],
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Cinta {
    pub puntos: Vec<PuntoDeCinta>,
    pub cerrada: bool,
}

impl Cinta {
    pub fn abierta(puntos: Vec<PuntoDeCinta>) -> Self {
        Self {
            puntos,
            cerrada: false,
        }
    }

    pub fn cerrada(puntos: Vec<PuntoDeCinta>) -> Self {
        Self {
            puntos,
            cerrada: true,
        }
    }

    pub fn suavizada(self, pasos: usize) -> Self {
        let cantidad = self.puntos.len();
        if pasos < 2 || cantidad < 3 {
            return self;
        }
        let tramos = if self.cerrada { cantidad } else { cantidad - 1 };
        let vecino = |indice: isize| -> &PuntoDeCinta {
            let indice = if self.cerrada {
                indice.rem_euclid(cantidad as isize)
            } else {
                indice.clamp(0, cantidad as isize - 1)
            };
            &self.puntos[indice as usize]
        };
        let mut puntos = Vec::with_capacity(tramos * pasos + 1);
        for tramo in 0..tramos as isize {
            let [antes, desde, hasta, despues] =
                [tramo - 1, tramo, tramo + 1, tramo + 2].map(vecino);
            for paso in 0..pasos {
                let avance = paso as f32 / pasos as f32;
                puntos.push(PuntoDeCinta {
                    lugar: catmull_rom(
                        [antes.lugar, desde.lugar, hasta.lugar, despues.lugar],
                        avance,
                    ),
                    ancho: desde.ancho + (hasta.ancho - desde.ancho) * avance,
                    color: Vec4::from(desde.color)
                        .lerp(Vec4::from(hasta.color), avance)
                        .to_array(),
                });
            }
        }
        if !self.cerrada {
            puntos.push(self.puntos[cantidad - 1]);
        }
        Self {
            puntos,
            cerrada: self.cerrada,
        }
    }
}

fn catmull_rom(puntos: [Vec3; 4], avance: f32) -> Vec3 {
    let [a, b, c, d] = puntos;
    let cuadrado = avance * avance;
    let cubo = cuadrado * avance;
    0.5 * (2.0 * b
        + (c - a) * avance
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * cuadrado
        + (3.0 * b - a - 3.0 * c + d) * cubo)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct VerticeDeCinta {
    posicion_y_lado: [f32; 4],
    tangente_y_ancho: [f32; 4],
    color: [f32; 4],
}

pub fn trazar_cintas(cintas: &[Cinta]) -> Vec<VerticeDeCinta> {
    let mut vertices = Vec::new();
    for cinta in cintas {
        trazar_cinta(&mut vertices, cinta);
    }
    vertices
}

fn trazar_cinta(vertices: &mut Vec<VerticeDeCinta>, cinta: &Cinta) {
    let puntos = &cinta.puntos;
    let cantidad = puntos.len();
    if cantidad < 2 {
        return;
    }
    let tangente = |indice: usize| -> Vec3 {
        let (antes, despues) = if cinta.cerrada {
            ((indice + cantidad - 1) % cantidad, (indice + 1) % cantidad)
        } else {
            (indice.saturating_sub(1), (indice + 1).min(cantidad - 1))
        };
        (puntos[despues].lugar - puntos[antes].lugar).normalize_or(Vec3::Z)
    };
    let borde = |indice: usize, lado: f32| -> VerticeDeCinta {
        let punto = &puntos[indice];
        VerticeDeCinta {
            posicion_y_lado: punto.lugar.extend(lado).to_array(),
            tangente_y_ancho: tangente(indice).extend(punto.ancho).to_array(),
            color: punto.color,
        }
    };
    let tramos = if cinta.cerrada {
        cantidad
    } else {
        cantidad - 1
    };
    for tramo in 0..tramos {
        let siguiente = (tramo + 1) % cantidad;
        let esquinas = [
            borde(tramo, -1.0),
            borde(tramo, 1.0),
            borde(siguiente, 1.0),
            borde(tramo, -1.0),
            borde(siguiente, 1.0),
            borde(siguiente, -1.0),
        ];
        vertices.extend(esquinas);
    }
}

const ATRIBUTOS: [wgpu::VertexAttribute; 3] = wgpu::vertex_attr_array![
    0 => Float32x4,
    1 => Float32x4,
    2 => Float32x4
];

pub fn disposicion_de_cintas() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<VerticeDeCinta>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATRIBUTOS,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Cinta, PuntoDeCinta, trazar_cintas};
    use glam::Vec3;

    fn punto(x: f32) -> PuntoDeCinta {
        PuntoDeCinta {
            lugar: Vec3::new(x, (x * 2.0).sin(), 0.0),
            ancho: 1.0 - x * 0.1,
            color: [1.0; 4],
        }
    }

    #[test]
    fn suavizar_pasa_por_los_puntos_originales() {
        let original = Cinta::abierta((0..5).map(|x| punto(x as f32)).collect());
        let suave = original.clone().suavizada(4);
        assert_eq!(suave.puntos.len(), 4 * 4 + 1);
        for (indice, punto) in original.puntos.iter().enumerate() {
            assert!(
                suave.puntos[indice * 4]
                    .lugar
                    .abs_diff_eq(punto.lugar, 1e-5)
            );
        }
    }

    #[test]
    fn cada_tramo_son_dos_triangulos_y_la_cerrada_une_el_final() {
        let puntos: Vec<_> = (0..6).map(|x| punto(x as f32)).collect();
        let abierta = Cinta::abierta(puntos.clone());
        let cerrada = Cinta::cerrada(puntos);
        assert_eq!(trazar_cintas(&[abierta]).len(), 5 * 6);
        assert_eq!(trazar_cintas(&[cerrada]).len(), 6 * 6);
        assert!(trazar_cintas(&[Cinta::abierta(vec![punto(0.0)])]).is_empty());
    }
}
