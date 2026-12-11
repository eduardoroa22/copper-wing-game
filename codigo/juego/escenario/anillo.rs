use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use super::paleta::{COBRE, COBRE_OSCURO, HUESO, LUZ_TEAL};
use crate::motor::{DatosModelo, Moldeador};

pub const RADIO_DEL_ANILLO: f32 = 62.0;
pub const GROSOR_DEL_ANILLO: f32 = 2.8;
const TRAMOS: usize = 36;
const FONDO_DEL_TUBO: f32 = 2.2;
const TRAMOS_POR_JUNTA: usize = 3;
const TRAMOS_POR_BANDA: usize = 3;
const LADOS_DE_LA_SECCION: usize = 8;

pub fn anillo_de_riego() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    for tramo in 0..TRAMOS {
        let inicio = seccion(angulo_de(tramo), GROSOR_DEL_ANILLO, FONDO_DEL_TUBO);
        let fin = seccion(angulo_de(tramo + 1), GROSOR_DEL_ANILLO, FONDO_DEL_TUBO);
        let tinte = if (tramo / TRAMOS_POR_BANDA).is_multiple_of(2) {
            COBRE
        } else {
            COBRE_OSCURO
        };
        let medio = angulo_de(tramo) + TAU / TRAMOS as f32 * 0.5;
        let interior = direccion(medio) * RADIO_DEL_ANILLO;
        moldeador.franja(tinte, &inicio, &fin, interior);
    }
    for junta in (0..TRAMOS).step_by(TRAMOS_POR_JUNTA) {
        let angulo = angulo_de(junta);
        let giro = Quat::from_rotation_z(angulo);
        let centro = direccion(angulo) * RADIO_DEL_ANILLO;
        moldeador.caja(
            HUESO,
            centro,
            Vec3::new(GROSOR_DEL_ANILLO * 1.5, 1.4, FONDO_DEL_TUBO * 1.6),
            giro,
        );
        let lampara = direccion(angulo) * (RADIO_DEL_ANILLO - GROSOR_DEL_ANILLO);
        moldeador.caja(LUZ_TEAL, lampara, Vec3::new(1.0, 1.7, 1.7), giro);
        let boquilla = direccion(angulo + TAU / TRAMOS as f32 * TRAMOS_POR_JUNTA as f32 * 0.5);
        moldeador.caja(
            COBRE_OSCURO,
            boquilla * (RADIO_DEL_ANILLO - GROSOR_DEL_ANILLO * 0.75),
            Vec3::new(0.9, 0.5, 0.5),
            Quat::from_rotation_z(angulo + TAU / TRAMOS as f32 * TRAMOS_POR_JUNTA as f32 * 0.5),
        );
    }
    moldeador.terminar()
}

fn angulo_de(tramo: usize) -> f32 {
    tramo as f32 / TRAMOS as f32 * TAU
}

fn direccion(angulo: f32) -> Vec3 {
    Vec3::new(angulo.cos(), angulo.sin(), 0.0)
}

fn seccion(angulo: f32, grosor: f32, fondo: f32) -> [Vec3; LADOS_DE_LA_SECCION] {
    let radial = direccion(angulo);
    std::array::from_fn(|lado| {
        let giro = lado as f32 / LADOS_DE_LA_SECCION as f32 * TAU;
        radial * (RADIO_DEL_ANILLO + giro.cos() * grosor * 0.5) + Vec3::Z * giro.sin() * fondo * 0.5
    })
}
#[cfg(test)]
mod pruebas {
    use super::{GROSOR_DEL_ANILLO, RADIO_DEL_ANILLO, anillo_de_riego};
    use glam::Vec2;

    #[test]
    fn el_anillo_deja_libre_el_centro() {
        let modelo = anillo_de_riego();
        let pieza = &modelo.piezas[0];
        let mas_cerca = pieza
            .vertices
            .iter()
            .map(|vertice| Vec2::new(vertice.posicion[0], vertice.posicion[1]).length())
            .fold(f32::MAX, f32::min);
        assert!(mas_cerca > RADIO_DEL_ANILLO - GROSOR_DEL_ANILLO * 2.0);
        assert!(pieza.vertices.len() / 3 < 1200);
    }
}
