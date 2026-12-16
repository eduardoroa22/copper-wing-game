use glam::Vec2;

use super::aeronave::Aeronave;
use super::granero::Granero;
use crate::motor::{Alineacion, Escena, Panel, Texto};

const COBRE: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const DORADO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const HUESO: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const TEAL: [f32; 4] = [0.45, 0.85, 0.8, 1.0];
const APAGADO: [f32; 4] = [0.68, 0.74, 0.74, 0.85];
const ROJIZO: [f32; 4] = [1.0, 0.5, 0.34, 1.0];
const COLUMNA: f32 = 0.45;
const CUERPO: f32 = 0.048;
const CASCO_DE_REFERENCIA: f32 = 9.0;
const AGILIDAD_DE_REFERENCIA: f32 = 1.3;
const CASILLAS: usize = 10;
pub const LUGAR_DE_LAS_SEMILLAS: Vec2 = Vec2::new(1.06, 0.72);
pub const PANEL: Panel = Panel {
    centro: Vec2::new(0.98, -0.04),
    medio_tamanio: Vec2::new(0.6, 0.62),
    resaltado: None,
};

pub fn escribir_el_hangar(
    escena: &mut Escena,
    aeronave: Aeronave,
    granero: &Granero,
    aviso: Option<&str>,
) {
    let ficha = aeronave.ficha();
    escena.escribir(Texto::centrado("HANGAR", Vec2::new(0.0, 0.84), 0.1, COBRE));
    en_la_columna(
        escena,
        &format!("{} SEMILLAS", granero.semillas()),
        LUGAR_DE_LAS_SEMILLAS,
        0.06,
        DORADO,
    );
    let casco = barra(ficha.casco as f32 / CASCO_DE_REFERENCIA);
    let agilidad = barra(ficha.agilidad / AGILIDAD_DE_REFERENCIA);
    let mut renglones = vec![
        (ficha.nombre.to_string(), 0.085, DORADO),
        (ficha.oficio.to_string(), CUERPO, TEAL),
        (format!("NIVEL {}", ficha.nivel.max(1)), CUERPO, HUESO),
        (format!("CASCO     {casco}"), CUERPO, HUESO),
        (format!("AGILIDAD  {agilidad}"), CUERPO, HUESO),
        (ficha.canion.nombre().to_string(), CUERPO, HUESO),
    ];
    for lanzadera in ficha.lanzaderas {
        let puestos = lanzadera.puestos.len();
        let contenido = format!("{} X{puestos}", lanzadera.misil.nombre());
        renglones.push((contenido, CUERPO, HUESO));
    }
    if ficha.drones > 0 {
        renglones.push((format!("DRONES X{}", ficha.drones), CUERPO, HUESO));
    }
    let mut altura = 0.45;
    for (contenido, alto, color) in renglones {
        en_la_columna(escena, &contenido, Vec2::new(COLUMNA, altura), alto, color);
        altura -= alto * 1.2 + 0.05;
    }
    let tuya = granero.tiene(aeronave);
    let alcanza = granero.semillas() >= ficha.precio;
    let (estado, color) = match (tuya, alcanza) {
        (true, _) => ("ES TUYA".to_string(), TEAL),
        (false, true) => (format!("CUESTA {} SEMILLAS", ficha.precio), DORADO),
        (false, false) => (format!("CUESTA {} SEMILLAS", ficha.precio), ROJIZO),
    };
    en_la_columna(escena, &estado, Vec2::new(COLUMNA, -0.56), 0.055, color);
    if let Some(aviso) = aviso {
        escena.escribir(Texto::centrado(aviso, Vec2::new(0.0, -0.74), 0.06, DORADO));
    }
    let orden = if tuya { "VOLAR CON ELLA" } else { "COMPRAR" };
    escena.escribir(Texto::centrado(
        &format!("A / D: CAMBIAR · ENTER: {orden} · ESC: VOLVER"),
        Vec2::new(0.0, -0.86),
        0.05,
        APAGADO,
    ));
}

fn en_la_columna(escena: &mut Escena, contenido: &str, lugar: Vec2, alto: f32, color: [f32; 4]) {
    escena.escribir(
        Texto::centrado(contenido, lugar, alto, color)
            .alineado(Alineacion::Izquierda, 1.1)
            .anclado(Vec2::ZERO),
    );
}

fn barra(fraccion: f32) -> String {
    let llenas = (fraccion.clamp(0.0, 1.0) * CASILLAS as f32).round() as usize;
    "I".repeat(llenas) + &".".repeat(CASILLAS - llenas)
}
