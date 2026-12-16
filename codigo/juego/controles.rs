use glam::Vec2;

use crate::motor::{Alineacion, Escena, Texto};

const FILAS: [(&str, &str, &str); 13] = [
    ("MOVER", "FLECHAS O WASD", "PALANCA IZQ."),
    ("AFINAR LA MIRA", "-", "PALANCA DER."),
    ("RÁFAGA", "TOCAR ESPACIO", "A"),
    ("TIRO CARGADO", "MANTENER ESPACIO", "MANTENER A"),
    ("BOMBA SEMILLA", "F", "B"),
    ("MISILES", "V", "PALANCA DER. (PULSAR)"),
    ("DRONES", "G", "PALANCA IZQ. (PULSAR)"),
    ("DERRAPE", "Q / E", "LB / RB"),
    ("SACACORCHOS", "DOBLE Q / E", "DOBLE LB / RB"),
    ("MEDIA VUELTA", "C (CAMPO ABIERTO)", "Y"),
    ("TURBO", "SHIFT", "LT / RT"),
    ("MANIOBRAS", "DOBLE FLECHA", "DOBLE CRUCETA"),
    ("PAUSA", "ESC", "START"),
];
const MANIOBRAS: &str = "IZQUIERDA O DERECHA: TIRABUZÓN · ARRIBA: LOOPING · ABAJO: PICADO";
const DISPARO_CONTINUO: &str =
    "CON DISPARO CONTINUO (OPCIONES): ESPACIO DISPARA SIN PARAR Y R / X CARGA";
const COLUMNAS: [f32; 3] = [-0.68, -0.18, 0.32];
const ALTURA_DE_LOS_ENCABEZADOS: f32 = 0.36;
const PRIMERA_FILA: f32 = 0.28;
const SEPARACION: f32 = 0.062;
const ALTO_DE_LETRA: f32 = 0.037;
const ALTO_DE_LA_NOTA: f32 = 0.03;
const ANCHO_DE_COLUMNA: f32 = 0.5;
const ANCHO_DE_LA_NOTA: f32 = 1.5;
const COLOR_DE_ENCABEZADO: [f32; 4] = [0.45, 0.85, 0.8, 1.0];
const COLOR_DE_ACCION: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_DE_TECLA: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const COLOR_DE_LA_NOTA: [f32; 4] = [0.75, 0.72, 0.64, 1.0];

pub fn escribir_controles(escena: &mut Escena) {
    escribir_celda(
        escena,
        "TECLADO",
        1,
        ALTURA_DE_LOS_ENCABEZADOS,
        COLOR_DE_ENCABEZADO,
    );
    escribir_celda(
        escena,
        "MANDO",
        2,
        ALTURA_DE_LOS_ENCABEZADOS,
        COLOR_DE_ENCABEZADO,
    );
    for (numero, (accion, teclado, mando)) in FILAS.iter().enumerate() {
        let altura = altura_de_fila(numero);
        escribir_celda(escena, accion, 0, altura, COLOR_DE_ACCION);
        escribir_celda(escena, teclado, 1, altura, COLOR_DE_TECLA);
        escribir_celda(escena, mando, 2, altura, COLOR_DE_TECLA);
    }
    for (numero, nota) in [MANIOBRAS, DISPARO_CONTINUO].into_iter().enumerate() {
        escena.escribir(
            Texto::centrado(
                nota,
                Vec2::new(0.0, altura_de_fila(FILAS.len() + numero)),
                ALTO_DE_LA_NOTA,
                COLOR_DE_LA_NOTA,
            )
            .alineado(Alineacion::Centro, ANCHO_DE_LA_NOTA)
            .anclado(Vec2::ZERO),
        );
    }
}

pub fn altura_bajo_los_controles() -> f32 {
    altura_de_fila(FILAS.len() + 2)
}

fn altura_de_fila(numero: usize) -> f32 {
    PRIMERA_FILA - numero as f32 * SEPARACION
}

fn escribir_celda(
    escena: &mut Escena,
    contenido: &str,
    columna: usize,
    altura: f32,
    color: [f32; 4],
) {
    escena.escribir(
        Texto::centrado(
            contenido,
            Vec2::new(COLUMNAS[columna], altura),
            ALTO_DE_LETRA,
            color,
        )
        .alineado(Alineacion::Izquierda, ANCHO_DE_COLUMNA)
        .anclado(Vec2::ZERO),
    );
}

#[cfg(test)]
mod pruebas {
    use super::{FILAS, MANIOBRAS};

    #[test]
    fn cada_arma_dice_su_tecla_y_su_boton() {
        for accion in [
            "RÁFAGA",
            "TIRO CARGADO",
            "BOMBA SEMILLA",
            "MISILES",
            "DRONES",
            "DERRAPE",
            "SACACORCHOS",
            "MEDIA VUELTA",
            "TURBO",
            "MANIOBRAS",
        ] {
            let fila = FILAS.iter().find(|fila| fila.0 == accion);
            assert!(fila.is_some_and(|fila| !fila.1.is_empty() && !fila.2.is_empty()));
        }
    }

    #[test]
    fn la_nota_nombra_las_tres_maniobras() {
        for maniobra in ["TIRABUZÓN", "LOOPING", "PICADO"] {
            assert!(MANIOBRAS.contains(maniobra));
        }
    }
}
