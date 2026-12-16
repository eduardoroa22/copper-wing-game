use glam::Vec2;

use super::estadisticas::Estadisticas;
use super::medallas::Medalla;
use crate::motor::{Alineacion, Escena, Panel, Texto};

const PANEL_DE_RESULTADOS: Panel = Panel {
    centro: Vec2::new(0.0, -0.04),
    medio_tamanio: Vec2::new(0.66, 0.6),
    resaltado: None,
};
const VELO: [f32; 4] = [0.01, 0.02, 0.04, 0.45];
const COLOR_DEL_TITULO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const COLOR_DEL_CONCEPTO: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_DEL_VALOR: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const COLOR_DE_LA_AYUDA: [f32; 4] = [0.85, 0.85, 0.85, 0.9];
const COLOR_DE_LA_NOVEDAD: [f32; 4] = [0.45, 0.95, 0.85, 1.0];
const COLUMNA_DEL_CONCEPTO: f32 = -0.5;
const COLUMNA_DEL_VALOR: f32 = 0.12;
const ANCHO_DE_COLUMNA: f32 = 0.6;
const PRIMERA_FILA: f32 = 0.3;
const SEPARACION: f32 = 0.068;
const AYUDA: &str = "ENTER: MAPA DE LUNAS";

pub struct Balance<'a> {
    pub puntos: u32,
    pub estadisticas: &'a Estadisticas,
    pub medalla: Medalla,
    pub mejor: Option<Medalla>,
    pub es_nueva: bool,
    pub luna: &'static str,
    pub en_el_granero: u32,
}

pub fn componer_resultados(escena: &mut Escena, resultado: &Balance) {
    escena.interfaz.velo = VELO;
    escena.interfaz.panel = Some(PANEL_DE_RESULTADOS);
    escena.interfaz.transmision = None;
    escena.retrato = None;
    escribir(
        escena,
        &format!("{} COMPLETADA", resultado.luna),
        Vec2::new(0.0, 0.44),
        0.075,
        COLOR_DEL_TITULO,
    );
    let estadisticas = resultado.estadisticas;
    let rescate = if estadisticas.mateo_a_salvo {
        "A SALVO"
    } else {
        "SE RETIRÓ"
    };
    let filas = [
        ("PUNTOS", resultado.puntos.to_string()),
        (
            "PRECISIÓN",
            format!("{:.0} %", 100.0 * estadisticas.precision()),
        ),
        ("DERRIBOS", estadisticas.derribos.to_string()),
        (
            "SEMILLAS",
            format!(
                "{} (TIENES {})",
                estadisticas.semillas, resultado.en_el_granero
            ),
        ),
        ("MEJOR COSECHA", format!("X{}", estadisticas.combo_maximo)),
        ("MATEO", rescate.to_string()),
    ];
    for (numero, (concepto, valor)) in filas.iter().enumerate() {
        let altura = PRIMERA_FILA - numero as f32 * SEPARACION;
        escribir_celda(
            escena,
            concepto,
            COLUMNA_DEL_CONCEPTO,
            altura,
            COLOR_DEL_CONCEPTO,
        );
        escribir_celda(escena, valor, COLUMNA_DEL_VALOR, altura, COLOR_DEL_VALOR);
    }
    let medalla = resultado.medalla;
    let rotulo = format!("MEDALLA: {}", medalla.nombre());
    escribir(
        escena,
        &rotulo,
        Vec2::new(0.0, -0.17),
        0.085,
        medalla.color(),
    );
    let (nota, color) = match resultado.mejor {
        _ if resultado.es_nueva => ("¡NUEVA MEJOR MEDALLA!".to_string(), COLOR_DE_LA_NOVEDAD),
        Some(mejor) => (format!("TU MEJOR: {}", mejor.nombre()), COLOR_DE_LA_AYUDA),
        None => (String::new(), COLOR_DE_LA_AYUDA),
    };
    escribir(escena, &nota, Vec2::new(0.0, -0.3), 0.045, color);
    escribir(
        escena,
        AYUDA,
        Vec2::new(0.0, -0.52),
        0.042,
        COLOR_DE_LA_AYUDA,
    );
}

fn escribir(escena: &mut Escena, contenido: &str, lugar: Vec2, alto: f32, color: [f32; 4]) {
    escena.escribir(Texto::centrado(contenido, lugar, alto, color).anclado(Vec2::ZERO));
}

fn escribir_celda(
    escena: &mut Escena,
    contenido: &str,
    columna: f32,
    altura: f32,
    color: [f32; 4],
) {
    escena.escribir(
        Texto::centrado(contenido, Vec2::new(columna, altura), 0.05, color)
            .alineado(Alineacion::Izquierda, ANCHO_DE_COLUMNA)
            .anclado(Vec2::ZERO),
    );
}
