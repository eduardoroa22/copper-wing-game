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
const COLOR_DEL_NOMBRE_EN_ALARMA: [f32; 4] = [0.95, 0.92, 0.84, 1.0];
const COLOR_DE_LA_LINEA: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const LUMINANCIA_DE_ALARMA: f32 = 0.40;
const DURACION_DE_LA_INTERFERENCIA: f32 = 0.15;

const fn recuadro(izquierda: f32, abajo: f32, ancho: f32, alto: f32) -> Recuadro {
    Recuadro {
        ancla: ABAJO_AL_CENTRO,
        esquina: Vec2::new(izquierda, abajo),
        tamanio: Vec2::new(ancho, alto),
    }
}

pub fn transmision(color: [f32; 3], tiempo: f32, con_lamina: bool) -> Transmision {
    Transmision {
        caja: CAJA_DE_RADIO,
        retrato: MARCO_DEL_RETRATO,
        placa: PLACA_DEL_NOMBRE,
        color,
        tiempo,
        con_lamina,
        interferencia: interferencia_de_entrada(tiempo),
    }
}

fn interferencia_de_entrada(tiempo: f32) -> f32 {
    if (0.0..DURACION_DE_LA_INTERFERENCIA).contains(&tiempo) {
        1.0 - tiempo / DURACION_DE_LA_INTERFERENCIA
    } else {
        0.0
    }
}

fn luminancia([rojo, verde, azul]: [f32; 3]) -> f32 {
    0.2126 * rojo + 0.7152 * verde + 0.0722 * azul
}

fn color_del_nombre(animo: [f32; 3]) -> [f32; 4] {
    if luminancia(animo) < LUMINANCIA_DE_ALARMA {
        COLOR_DEL_NOMBRE_EN_ALARMA
    } else {
        COLOR_DEL_NOMBRE
    }
}

pub fn escribir_transmision(escena: &mut Escena, nombre: &str, linea: &str, animo: [f32; 3]) {
    let color = color_del_nombre(animo);
    escena.escribir(
        Texto::centrado(nombre, LUGAR_DEL_NOMBRE, ALTO_DEL_NOMBRE, color).anclado(ABAJO_AL_CENTRO),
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

#[cfg(test)]
mod pruebas {
    use super::{
        COLOR_DEL_NOMBRE, COLOR_DEL_NOMBRE_EN_ALARMA, DURACION_DE_LA_INTERFERENCIA,
        color_del_nombre, interferencia_de_entrada,
    };
    use crate::juego::gestos::GestoDeBrujula;

    #[test]
    fn el_nombre_es_crema_sobre_la_alarma_y_oscuro_sobre_los_demas_animos() {
        assert_eq!(
            color_del_nombre([1.0, 0.2, 0.12]),
            COLOR_DEL_NOMBRE_EN_ALARMA
        );
        for animo in [[1.0, 0.75, 0.25], [0.4, 1.0, 0.45], [0.35, 0.9, 0.82]] {
            assert_eq!(color_del_nombre(animo), COLOR_DEL_NOMBRE);
        }
        assert_eq!(
            color_del_nombre(GestoDeBrujula::Azul.color()),
            COLOR_DEL_NOMBRE
        );
    }

    #[test]
    fn el_parpadeo_de_entrada_dura_quince_centesimas_y_se_apaga() {
        assert!((DURACION_DE_LA_INTERFERENCIA - 0.15).abs() < 1e-6);
        assert!((interferencia_de_entrada(0.0) - 1.0).abs() < 1e-6);
        assert!(interferencia_de_entrada(0.075) > 0.4);
        assert!(interferencia_de_entrada(0.14) > 0.0);
        assert!(interferencia_de_entrada(0.14) < interferencia_de_entrada(0.05));
        for tiempo in [0.15, 0.16, 1.0, 5.0] {
            assert_eq!(interferencia_de_entrada(tiempo), 0.0);
        }
    }
}
