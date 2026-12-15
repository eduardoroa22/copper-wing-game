use glam::Vec2;

use crate::motor::Retal;

pub const LAMINA_DE_MATERIALES: &str = "materiales.jpg";
const CUADRANTE: f32 = 0.5;
const PLACAS_POR_LADO: usize = 3;
const TABLAS_POR_LADO: usize = 6;
const MARGEN: f32 = 0.004;

pub const ROJO: Retal = cuarto(0.5, 0.5);
pub const LATON: Retal = cuarto(0.75, 0.5);
pub const HUESO: Retal = cuarto(0.5, 0.75);
pub const HIERRO: Retal = cuarto(0.75, 0.75);
const CENTRO_SIN_REMACHES: (Vec2, Vec2) = (Vec2::splat(0.14), Vec2::splat(0.86));

const fn cuarto(columna: f32, fila: f32) -> Retal {
    Retal::nuevo(
        Vec2::new(columna + MARGEN, fila + MARGEN),
        Vec2::new(columna + 0.25 - MARGEN, fila + 0.25 - MARGEN),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chapa {
    Cobre,
    Acero,
}

impl Chapa {
    fn columna(self) -> f32 {
        match self {
            Chapa::Cobre => 0.0,
            Chapa::Acero => CUADRANTE,
        }
    }

    pub fn fila(self, fila: usize) -> Retal {
        let alto = CUADRANTE / PLACAS_POR_LADO as f32;
        let arriba = (fila % PLACAS_POR_LADO) as f32 * alto;
        Retal::nuevo(
            Vec2::new(self.columna() + MARGEN, arriba + MARGEN * 0.5),
            Vec2::new(
                self.columna() + CUADRANTE - MARGEN,
                arriba + alto - MARGEN * 0.5,
            ),
        )
    }

    pub fn placa(self, indice: usize) -> Retal {
        let columna = (indice % PLACAS_POR_LADO) as f32 / PLACAS_POR_LADO as f32;
        let ancho = 1.0 / PLACAS_POR_LADO as f32;
        self.fila(indice / PLACAS_POR_LADO)
            .parte(Vec2::new(columna, 0.0), Vec2::new(columna + ancho, 1.0))
    }
}

pub fn liso(retal: Retal) -> Retal {
    retal.parte(CENTRO_SIN_REMACHES.0, CENTRO_SIN_REMACHES.1)
}

pub fn tabla(indice: usize) -> Retal {
    let alto = CUADRANTE / TABLAS_POR_LADO as f32;
    let arriba = CUADRANTE + (indice % TABLAS_POR_LADO) as f32 * alto;
    Retal::nuevo(
        Vec2::new(MARGEN * 2.0, arriba + MARGEN),
        Vec2::new(CUADRANTE - MARGEN * 2.0, arriba + alto - MARGEN),
    )
}

pub fn veta(indice: usize) -> Retal {
    tabla(indice).parte(Vec2::new(0.16, 0.15), Vec2::new(0.84, 0.85))
}
