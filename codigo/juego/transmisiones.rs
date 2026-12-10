use glam::Vec2;

use super::sucesos::Suceso;
use crate::motor::{Alineacion, Escena, Texto};

const DURACION_DE_LA_LINEA: f32 = 3.2;
const DESCANSO_ENTRE_LINEAS: f32 = 9.0;
const NOMBRE_DE_BRUJULA: &str = "BRÚJULA";
const LINEA_DE_SEMILLA: &str = "¡Semilla dorada! Germinación estimada: 98 %.";
const LINEA_DE_SOBRECALENTAMIENTO: &str =
    "Temperatura del cañón: como el verano del 19. Suelta el gatillo.";
const LINEA_DE_BIDON: &str = "Combustible de tractor. Octanaje dudoso, pero el cañón lo agradece.";
const COLOR_DEL_NOMBRE: [f32; 4] = [1.0, 0.75, 0.25, 1.0];
const COLOR_DE_LA_LINEA: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const LUGAR_DEL_NOMBRE: Vec2 = Vec2::new(0.0, -0.6);
const LUGAR_DE_LA_LINEA: Vec2 = Vec2::new(0.0, -0.67);

#[derive(Default)]
pub struct Transmisiones {
    linea: Option<&'static str>,
    tiempo_en_pantalla: f32,
    descanso: f32,
}

impl Transmisiones {
    pub fn reaccionar(&mut self, sucesos: &[Suceso]) {
        if self.linea.is_some() || self.descanso > 0.0 {
            return;
        }
        self.linea = sucesos.iter().find_map(linea_para);
        self.tiempo_en_pantalla = 0.0;
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.descanso = (self.descanso - delta).max(0.0);
        if self.linea.is_none() {
            return;
        }
        self.tiempo_en_pantalla += delta;
        if self.tiempo_en_pantalla >= DURACION_DE_LA_LINEA {
            self.linea = None;
            self.descanso = DESCANSO_ENTRE_LINEAS;
        }
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let Some(linea) = self.linea else {
            return;
        };
        escena.escribir(texto(
            NOMBRE_DE_BRUJULA,
            LUGAR_DEL_NOMBRE,
            0.036,
            COLOR_DEL_NOMBRE,
        ));
        escena.escribir(texto(linea, LUGAR_DE_LA_LINEA, 0.044, COLOR_DE_LA_LINEA));
    }
}

fn linea_para(suceso: &Suceso) -> Option<&'static str> {
    match suceso {
        Suceso::SemillaRecogida => Some(LINEA_DE_SEMILLA),
        Suceso::Sobrecalentamiento => Some(LINEA_DE_SOBRECALENTAMIENTO),
        Suceso::BidonRecogido => Some(LINEA_DE_BIDON),
        _ => None,
    }
}

fn texto(contenido: &str, posicion: Vec2, alto: f32, color: [f32; 4]) -> Texto {
    Texto {
        contenido: contenido.to_string(),
        posicion,
        alto,
        ancho_maximo: 1.5,
        color,
        alineacion: Alineacion::Centro,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DESCANSO_ENTRE_LINEAS, DURACION_DE_LA_LINEA, LINEA_DE_SEMILLA, Transmisiones};
    use crate::juego::sucesos::Suceso;

    #[test]
    fn brujula_habla_una_vez_y_luego_descansa() {
        let mut transmisiones = Transmisiones::default();
        transmisiones.reaccionar(&[Suceso::Disparo]);
        assert!(transmisiones.linea.is_none());
        transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
        assert_eq!(transmisiones.linea, Some(LINEA_DE_SEMILLA));
        transmisiones.actualizar(DURACION_DE_LA_LINEA + 0.1);
        assert!(transmisiones.linea.is_none());
        transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
        assert!(transmisiones.linea.is_none());
        transmisiones.actualizar(DESCANSO_ENTRE_LINEAS + 0.1);
        transmisiones.reaccionar(&[Suceso::BidonRecogido]);
        assert!(transmisiones.linea.is_some());
    }
}
