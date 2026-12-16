use glam::{Mat4, Vec2, Vec3};

use super::parcelas::azar_de;

pub const LECHO: f32 = -38.0;
const CELDA: Vec2 = Vec2::new(62.0, 88.0);
const COLUMNAS: i32 = 6;
const FONDO_VISIBLE: f32 = 620.0;
const FRENTE_VISIBLE: f32 = 50.0;
const PARTE_CON_NENUFARES: f32 = 0.52;
const PARTE_CON_BARCA: f32 = 0.07;
const ANCHO_DEL_BARRO: f32 = 66.0;
const LARGO_DEL_BARRO: f32 = 94.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Adorno {
    Nenufares,
    Barca,
}

pub struct Laguna {
    orilla: f32,
}

impl Laguna {
    pub fn desde(orilla: f32) -> Self {
        Self { orilla }
    }

    pub fn adornos(&self, avance: f32, nivel: f32) -> impl Iterator<Item = (Adorno, Mat4)> {
        let orilla = self.orilla;
        let altura = nivel.max(LECHO + 0.5);
        celdas(avance, CELDA, COLUMNAS).filter_map(move |celda| {
            let suerte = azar_de(celda + Vec2::new(17.0, 5.0));
            let otra = azar_de(celda + Vec2::new(91.0, 44.0));
            let lejania = (celda.y + otra) * CELDA.y + avance;
            if avance - lejania < orilla {
                return None;
            }
            let adorno = if suerte < PARTE_CON_BARCA {
                Adorno::Barca
            } else if suerte < PARTE_CON_NENUFARES {
                Adorno::Nenufares
            } else {
                return None;
            };
            let lugar = Vec3::new((celda.x + suerte - 0.5) * CELDA.x, altura, lejania);
            let giro = Mat4::from_rotation_y(otra * 40.0);
            Some((adorno, Mat4::from_translation(lugar) * giro))
        })
    }

    pub fn lecho(&self, avance: f32, nivel: f32) -> impl Iterator<Item = Mat4> {
        let asoma = nivel < LECHO + 1.0;
        let losa = Vec2::new(ANCHO_DEL_BARRO, LARGO_DEL_BARRO);
        celdas(avance, losa, COLUMNAS)
            .filter(move |_| asoma)
            .map(move |celda| {
                let lugar = Vec3::new(celda.x * losa.x, LECHO, (celda.y + 0.5) * losa.y + avance);
                Mat4::from_translation(lugar)
            })
    }
}

fn celdas(avance: f32, tamanio: Vec2, columnas: i32) -> impl Iterator<Item = Vec2> {
    let primera = ((-FONDO_VISIBLE - avance) / tamanio.y).floor() as i32;
    let ultima = ((FRENTE_VISIBLE - avance) / tamanio.y).floor() as i32;
    (primera..=ultima).flat_map(move |fila| {
        (-columnas..=columnas).map(move |columna| Vec2::new(columna as f32, fila as f32))
    })
}

#[cfg(test)]
mod pruebas {
    use super::{LECHO, Laguna};

    #[test]
    fn la_laguna_tiene_nenufares_y_el_lecho_solo_asoma_seco() {
        let laguna = Laguna::desde(0.0);
        let adornos = laguna.adornos(9_000.0, -22.0).count();
        assert!((25..80).contains(&adornos), "{adornos}");
        assert_eq!(laguna.lecho(9_000.0, -22.0).count(), 0);
        assert!(laguna.lecho(9_000.0, LECHO - 8.0).count() > 60);
        assert_eq!(Laguna::desde(20_000.0).adornos(9_000.0, -22.0).count(), 0);
    }
}
