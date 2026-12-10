use glam::Vec2;

use crate::motor::{ABAJO_AL_CENTRO, Alineacion, Escena, Recuadro, Texto, Transmision};

pub const MARCO_DEL_RETRATO: Recuadro = recuadro(-0.77, 0.08, 0.32, 0.32);
const CAJA_DE_RADIO: Recuadro = recuadro(-0.8, 0.05, 1.6, 0.38);
const PLACA_DEL_NOMBRE: Recuadro = recuadro(-0.41, 0.39, 0.3, 0.068);
const LUGAR_DEL_NOMBRE: Vec2 = Vec2::new(-0.26, 0.452);
const LUGAR_DE_LA_LINEA: Vec2 = Vec2::new(-0.4, 0.345);
const ALTO_DEL_NOMBRE: f32 = 0.05;
const ALTO_DE_LA_LINEA: f32 = 0.05;
const ANCHO_DE_LA_LINEA: f32 = 1.16;
const COLOR_DEL_NOMBRE: [f32; 4] = [0.03, 0.05, 0.06, 1.0];
const COLOR_DE_LA_LINEA: [f32; 4] = [0.95, 0.92, 0.82, 1.0];

const fn recuadro(izquierda: f32, abajo: f32, ancho: f32, alto: f32) -> Recuadro {
    Recuadro {
        ancla: ABAJO_AL_CENTRO,
        esquina: Vec2::new(izquierda, abajo),
        tamanio: Vec2::new(ancho, alto),
    }
}

pub fn transmision(color: [f32; 3], tiempo: f32) -> Transmision {
    Transmision {
        caja: CAJA_DE_RADIO,
        retrato: MARCO_DEL_RETRATO,
        placa: PLACA_DEL_NOMBRE,
        color,
        tiempo,
    }
}

pub fn escribir_transmision(escena: &mut Escena, nombre: &str, linea: &str) {
    escena.escribir(
        Texto::centrado(nombre, LUGAR_DEL_NOMBRE, ALTO_DEL_NOMBRE, COLOR_DEL_NOMBRE)
            .anclado(ABAJO_AL_CENTRO),
    );
    escena.escribir(
        Texto::centrado(
            linea,
            LUGAR_DE_LA_LINEA,
            ALTO_DE_LA_LINEA,
            COLOR_DE_LA_LINEA,
        )
        .anclado(ABAJO_AL_CENTRO)
        .alineado(Alineacion::Izquierda, ANCHO_DE_LA_LINEA),
    );
}
