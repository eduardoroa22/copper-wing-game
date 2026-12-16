use glam::{Mat4, Vec2, Vec3};

use super::NIVEL_DEL_AGUA;

const ANCHO_DE_LA_PARCELA: f32 = 68.0;
const LARGO_DE_LA_PARCELA: f32 = 96.0;
const COLUMNAS: i32 = 5;
const FONDO_VISIBLE: f32 = 620.0;
const FRENTE_VISIBLE: f32 = 60.0;
const PARTE_SEMBRADA: f32 = 0.6;
const PARTE_CON_CASA: f32 = 0.16;
const COLUMNA_LIBRE_DE_CASAS: i32 = 1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Parcela {
    pub forma: Mat4,
    pub esta_sembrada: bool,
    pub tiene_casa: bool,
    pub giro_de_la_casa: f32,
}

pub fn azar_de(celda: Vec2) -> f32 {
    let mezcla = (celda * Vec2::new(0.1031, 0.1130)).fract_gl();
    let suma = mezcla.x + mezcla.y * 37.17 + mezcla.dot(Vec2::new(mezcla.y, mezcla.x) + 33.33);
    (suma * (suma + 19.19)).rem_euclid(1.0)
}

pub fn parcelas_a_la_vista(avance: f32) -> impl Iterator<Item = Parcela> {
    let primera = ((-FONDO_VISIBLE - avance) / LARGO_DE_LA_PARCELA).floor() as i32;
    let ultima = ((FRENTE_VISIBLE - avance) / LARGO_DE_LA_PARCELA).floor() as i32;
    (primera..=ultima).flat_map(move |fila| {
        (-COLUMNAS..=COLUMNAS).map(move |columna| {
            let celda = Vec2::new(columna as f32, fila as f32);
            let lugar = Vec3::new(
                celda.x * ANCHO_DE_LA_PARCELA,
                NIVEL_DEL_AGUA,
                (celda.y + 0.5) * LARGO_DE_LA_PARCELA + avance,
            );
            let suerte = azar_de(celda);
            let otra = azar_de(celda + Vec2::new(57.0, 113.0));
            let en_el_borde =
                !(-COLUMNA_LIBRE_DE_CASAS..=COLUMNA_LIBRE_DE_CASAS).contains(&columna);
            Parcela {
                forma: Mat4::from_translation(lugar),
                esta_sembrada: suerte > PARTE_SEMBRADA,
                tiene_casa: en_el_borde && otra < PARTE_CON_CASA,
                giro_de_la_casa: otra * 40.0,
            }
        })
    })
}

#[cfg(test)]
mod pruebas {
    use super::{azar_de, parcelas_a_la_vista};
    use glam::Vec2;

    #[test]
    fn hay_parcelas_sembradas_y_espejos_y_ninguna_casa_en_el_camino() {
        for avance in [0.0, 5_000.0, 40_000.0] {
            let parcelas: Vec<_> = parcelas_a_la_vista(avance).collect();
            let sembradas = parcelas.iter().filter(|una| una.esta_sembrada).count();
            assert!(parcelas.len() < 110);
            assert!((15..70).contains(&sembradas), "{sembradas}");
            for una in parcelas.iter().filter(|una| una.tiene_casa) {
                assert!(una.forma.w_axis.x.abs() > 100.0);
            }
        }
    }

    #[test]
    fn la_suerte_de_una_parcela_esta_entre_cero_y_uno() {
        for numero in -300..300 {
            let suerte = azar_de(Vec2::new((numero % 7) as f32, numero as f32));
            assert!((0.0..1.0).contains(&suerte));
        }
    }
}
