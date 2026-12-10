use glam::Vec2;

use crate::motor::{ARRIBA_AL_CENTRO, Alineacion, Escena, Texto};

const LUGAR_DEL_NOMBRE_DEL_JEFE: Vec2 = Vec2::new(-0.47, -0.07);
const ALTO_DEL_NOMBRE_DEL_JEFE: f32 = 0.05;
const ANCHO_DEL_NOMBRE_DEL_JEFE: f32 = 1.0;
const COLOR_DEL_NOMBRE_DEL_JEFE: [f32; 4] = [1.0, 0.62, 0.32, 1.0];
const NOMBRE_DEL_TRILLADOR: &str = "TRILLADOR";
const NOMBRE_DE_LA_COSECHADORA: &str = "LA COSECHADORA";

pub fn escribir_nombre_del_jefe(escena: &mut Escena, es_el_trillador: bool) {
    let nombre = if es_el_trillador {
        NOMBRE_DEL_TRILLADOR
    } else {
        NOMBRE_DE_LA_COSECHADORA
    };
    escena.escribir(
        Texto::centrado(
            nombre,
            LUGAR_DEL_NOMBRE_DEL_JEFE,
            ALTO_DEL_NOMBRE_DEL_JEFE,
            COLOR_DEL_NOMBRE_DEL_JEFE,
        )
        .anclado(ARRIBA_AL_CENTRO)
        .alineado(Alineacion::Izquierda, ANCHO_DEL_NOMBRE_DEL_JEFE),
    );
}
