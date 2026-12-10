use glam::{Quat, Vec3};

use super::malla::Vertice;
use super::modelo::{DatosModelo, DatosPieza};
use crate::utilidades::ImagenColor;

const LADO_DE_LA_MUESTRA: u32 = 4;
const CANALES: usize = 4;
const ESQUINAS_DE_LA_CAJA: [Vec3; 8] = [
    Vec3::new(-0.5, -0.5, -0.5),
    Vec3::new(0.5, -0.5, -0.5),
    Vec3::new(0.5, -0.5, 0.5),
    Vec3::new(-0.5, -0.5, 0.5),
    Vec3::new(-0.5, 0.5, -0.5),
    Vec3::new(0.5, 0.5, -0.5),
    Vec3::new(0.5, 0.5, 0.5),
    Vec3::new(-0.5, 0.5, 0.5),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tinte([u8; CANALES]);

impl Tinte {
    pub const fn mate(color: [u8; 3]) -> Self {
        Self([color[0], color[1], color[2], u8::MAX])
    }

    pub const fn luminoso(color: [u8; 3]) -> Self {
        Self([color[0], color[1], color[2], 0])
    }
}

#[derive(Default)]
pub struct Moldeador {
    tintes: Vec<Tinte>,
    caras: Vec<([Vec3; 3], usize)>,
}

impl Moldeador {
    pub fn nuevo() -> Self {
        Self::default()
    }

    pub fn triangulo(&mut self, tinte: Tinte, esquinas: [Vec3; 3], interior: Vec3) {
        let [a, b, c] = esquinas;
        let normal = (b - a).cross(c - a);
        let centro = (a + b + c) / 3.0;
        let ordenadas = if normal.dot(centro - interior) < 0.0 {
            [a, c, b]
        } else {
            [a, b, c]
        };
        let indice = self.indice_del_tinte(tinte);
        self.caras.push((ordenadas, indice));
    }

    pub fn poligono(&mut self, tinte: Tinte, contorno: &[Vec3], interior: Vec3) {
        if contorno.len() > 4 {
            let centro = centro_de(contorno);
            let lados = contorno.len();
            for lado in 0..lados {
                let cara = [centro, contorno[lado], contorno[(lado + 1) % lados]];
                self.triangulo(tinte, cara, interior);
            }
            return;
        }
        let Some((primero, resto)) = contorno.split_first() else {
            return;
        };
        for par in resto.windows(2) {
            self.triangulo(tinte, [*primero, par[0], par[1]], interior);
        }
    }

    pub fn franja(&mut self, tinte: Tinte, abajo: &[Vec3], arriba: &[Vec3], interior: Vec3) {
        let lados = abajo.len().min(arriba.len());
        for lado in 0..lados {
            let siguiente = (lado + 1) % lados;
            let cara = [
                abajo[lado],
                abajo[siguiente],
                arriba[siguiente],
                arriba[lado],
            ];
            self.poligono(tinte, &cara, interior);
        }
    }

    pub fn prisma(&mut self, tinte: Tinte, abajo: &[Vec3], arriba: &[Vec3]) {
        let interior = centro_de(abajo).midpoint(centro_de(arriba));
        self.franja(tinte, abajo, arriba, interior);
        self.poligono(tinte, abajo, interior);
        self.poligono(tinte, arriba, interior);
    }

    pub fn piramide(&mut self, tinte: Tinte, base: &[Vec3], punta: Vec3) {
        let interior = centro_de(base).lerp(punta, 0.25);
        self.abanico(tinte, base, punta, interior);
        self.poligono(tinte, base, interior);
    }

    pub fn abanico(&mut self, tinte: Tinte, base: &[Vec3], punta: Vec3, interior: Vec3) {
        let lados = base.len();
        for lado in 0..lados {
            let cara = [base[lado], base[(lado + 1) % lados], punta];
            self.triangulo(tinte, cara, interior);
        }
    }

    pub fn caja(&mut self, tinte: Tinte, centro: Vec3, tamanio: Vec3, giro: Quat) {
        let esquinas = ESQUINAS_DE_LA_CAJA.map(|esquina| centro + giro * (esquina * tamanio));
        self.prisma(tinte, &esquinas[..4], &esquinas[4..]);
    }

    pub fn terminar(self) -> DatosModelo {
        let cantidad = self.tintes.len().max(1) as f32;
        let mut vertices = Vec::with_capacity(self.caras.len() * 3);
        for (esquinas, indice) in &self.caras {
            let [a, b, c] = *esquinas;
            let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
            let coordenada = [(*indice as f32 + 0.5) / cantidad, 0.5];
            vertices.extend(esquinas.iter().map(|esquina| Vertice {
                posicion: esquina.to_array(),
                normal: normal.to_array(),
                coordenada,
            }));
        }
        let indices = (0..vertices.len() as u32).collect();
        DatosModelo {
            piezas: vec![DatosPieza {
                vertices,
                indices,
                imagen: paleta(&self.tintes),
            }],
        }
    }

    fn indice_del_tinte(&mut self, tinte: Tinte) -> usize {
        if let Some(indice) = self.tintes.iter().position(|otro| *otro == tinte) {
            return indice;
        }
        self.tintes.push(tinte);
        self.tintes.len() - 1
    }
}

pub fn contorno(centro: Vec3, radios: impl IntoIterator<Item = (f32, f32)>) -> Vec<Vec3> {
    let radios: Vec<(f32, f32)> = radios.into_iter().collect();
    let lados = radios.len().max(1) as f32;
    radios
        .iter()
        .enumerate()
        .map(|(lado, (radio_x, radio_z))| {
            let angulo = lado as f32 / lados * std::f32::consts::TAU;
            centro + Vec3::new(angulo.cos() * radio_x, 0.0, -angulo.sin() * radio_z)
        })
        .collect()
}

fn centro_de(puntos: &[Vec3]) -> Vec3 {
    puntos.iter().copied().sum::<Vec3>() / puntos.len().max(1) as f32
}

fn paleta(tintes: &[Tinte]) -> ImagenColor {
    let tintes = if tintes.is_empty() {
        &[Tinte::mate([255; 3])][..]
    } else {
        tintes
    };
    let ancho = tintes.len() as u32 * LADO_DE_LA_MUESTRA;
    let fila: Vec<u8> = tintes
        .iter()
        .flat_map(|tinte| (0..LADO_DE_LA_MUESTRA).flat_map(move |_| tinte.0))
        .collect();
    let pixeles = (0..LADO_DE_LA_MUESTRA)
        .flat_map(|_| fila.iter().copied())
        .collect();
    ImagenColor {
        ancho,
        alto: LADO_DE_LA_MUESTRA,
        pixeles,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{CANALES, LADO_DE_LA_MUESTRA, Moldeador, Tinte};
    use glam::{Quat, Vec3};

    #[test]
    fn la_caja_moldeada_mira_hacia_afuera_y_usa_su_tinte() {
        let mut moldeador = Moldeador::nuevo();
        let rojo = Tinte::luminoso([255, 0, 0]);
        moldeador.caja(
            Tinte::mate([10, 20, 30]),
            Vec3::ZERO,
            Vec3::ONE,
            Quat::IDENTITY,
        );
        moldeador.caja(
            rojo,
            Vec3::X * 3.0,
            Vec3::splat(2.0),
            Quat::from_rotation_y(0.7),
        );
        let modelo = moldeador.terminar();
        let pieza = &modelo.piezas[0];
        assert_eq!(pieza.vertices.len(), 24 * 3);
        assert_eq!(pieza.imagen.ancho, 2 * LADO_DE_LA_MUESTRA);
        for triangulo in pieza.vertices.chunks(3) {
            let centro = triangulo
                .iter()
                .map(|vertice| Vec3::from(vertice.posicion))
                .sum::<Vec3>()
                / 3.0;
            let normal = Vec3::from(triangulo[0].normal);
            let origen = if centro.x > 1.0 {
                Vec3::X * 3.0
            } else {
                Vec3::ZERO
            };
            assert!(normal.dot(centro - origen) > 0.0);
        }
        let ultimo = pieza
            .vertices
            .last()
            .map_or([0.0; 2], |vertice| vertice.coordenada);
        let columna = (ultimo[0] * pieza.imagen.ancho as f32) as usize;
        let pixel = &pieza.imagen.pixeles[columna * CANALES..columna * CANALES + CANALES];
        assert_eq!(pixel, [255, 0, 0, 0]);
    }
}
