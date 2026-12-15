use std::f32::consts::PI;

use glam::Vec3;

use crate::juego::amenazas::Blanco;
use crate::juego::morro::LineaDeTiro;

const SEMIANGULO_DE_FIJACION: f32 = 12.0 * PI / 180.0;
const ALCANCE_DE_FIJACION: f32 = 280.0;
const CERCANIA_MINIMA: f32 = 6.0;
const TOLERANCIA_DE_SEGUIMIENTO: f32 = 6.0;

pub fn seguir(previo: Vec3, blancos: &[Blanco], delta: f32) -> Option<Blanco> {
    blancos
        .iter()
        .map(|blanco| {
            (
                blanco,
                blanco.centro.distance(previo + blanco.velocidad * delta),
            )
        })
        .filter(|(blanco, distancia)| *distancia <= blanco.radio + TOLERANCIA_DE_SEGUIMIENTO)
        .min_by(|uno, otro| uno.1.total_cmp(&otro.1))
        .map(|(blanco, _)| *blanco)
}

pub fn fijar(
    linea: LineaDeTiro,
    blancos: &[Blanco],
    previo: Option<Vec3>,
    delta: f32,
) -> Option<Blanco> {
    let en_el_cono = |blanco: &Blanco| angulo_hasta(linea, blanco.centro).is_some();
    previo
        .and_then(|previo| seguir(previo, blancos, delta))
        .filter(en_el_cono)
        .or_else(|| {
            blancos
                .iter()
                .filter_map(|blanco| {
                    angulo_hasta(linea, blanco.centro).map(|angulo| (blanco, angulo))
                })
                .min_by(|uno, otro| uno.1.total_cmp(&otro.1))
                .map(|(blanco, _)| *blanco)
        })
}

fn angulo_hasta(linea: LineaDeTiro, punto: Vec3) -> Option<f32> {
    let hacia = punto - linea.origen;
    let distancia = hacia.length();
    if !(CERCANIA_MINIMA..=ALCANCE_DE_FIJACION).contains(&distancia) {
        return None;
    }
    let angulo = linea.rumbo.angle_between(hacia);
    (angulo <= SEMIANGULO_DE_FIJACION).then_some(angulo)
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::{fijar, seguir};
    use crate::juego::amenazas::Blanco;
    use crate::juego::morro::LineaDeTiro;

    fn blanco(centro: Vec3) -> Blanco {
        Blanco {
            centro,
            velocidad: Vec3::Z * 70.0,
            radio: 1.5,
        }
    }

    const LINEA: LineaDeTiro = LineaDeTiro {
        origen: Vec3::ZERO,
        rumbo: Vec3::NEG_Z,
    };

    #[test]
    fn fija_el_blanco_mas_centrado_dentro_del_cono() {
        let blancos = [
            blanco(Vec3::new(12.0, 0.0, -100.0)),
            blanco(Vec3::new(4.0, 0.0, -100.0)),
            blanco(Vec3::new(60.0, 0.0, -100.0)),
        ];
        let fijado = fijar(LINEA, &blancos, None, 0.0).map(|blanco| blanco.centro);
        assert_eq!(fijado, Some(Vec3::new(4.0, 0.0, -100.0)));
        assert!(fijar(LINEA, &blancos[2..], None, 0.0).is_none());
    }

    #[test]
    fn mantiene_el_blanco_previo_aunque_otro_quede_mas_centrado() {
        let blancos = [
            blanco(Vec3::new(0.0, 0.0, -100.0)),
            blanco(Vec3::new(14.0, 0.0, -100.0)),
        ];
        let previo = Some(Vec3::new(14.0, 0.0, -101.0));
        let fijado = fijar(LINEA, &blancos, previo, 0.0).map(|blanco| blanco.centro);
        assert_eq!(fijado, Some(Vec3::new(14.0, 0.0, -100.0)));
        assert!(seguir(Vec3::new(40.0, 0.0, -100.0), &blancos, 0.0).is_none());
    }
}
