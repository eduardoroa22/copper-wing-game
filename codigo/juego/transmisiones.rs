use glam::Vec2;

use super::sucesos::Suceso;
use crate::motor::{Escena, Texto};

const DESCANSO_ENTRE_LINEAS: f32 = 9.0;
const DURACION_MINIMA: f32 = 2.0;
const DURACION_MAXIMA: f32 = 5.0;
const DURACION_BASE: f32 = 1.2;
const DURACION_POR_LETRA: f32 = 0.06;
const LINEA_DE_SEMILLA: &str = "¡Semilla dorada! Germinación estimada: 98 %.";
const LINEA_DE_SOBRECALENTAMIENTO: &str =
    "Temperatura del cañón: como el verano del 19. Suelta el gatillo.";
const LINEA_DE_BIDON: &str = "Combustible de tractor. Octanaje dudoso, pero el cañón lo agradece.";
const COLOR_DE_BRUJULA: [f32; 3] = [1.0, 0.75, 0.25];
const COLOR_DE_BRUJULA_CONTENTA: [f32; 3] = [0.4, 1.0, 0.45];
const COLOR_DE_BRUJULA_EN_ALARMA: [f32; 3] = [1.0, 0.2, 0.12];
const COLOR_DE_RO: [f32; 3] = [0.35, 0.9, 0.82];
const COLOR_DE_LA_LINEA: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const LUGAR_DEL_NOMBRE: Vec2 = Vec2::new(0.0, -0.6);
const LUGAR_DE_LA_LINEA: Vec2 = Vec2::new(0.0, -0.67);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hablante {
    Brujula,
    Ro,
}

#[derive(Default)]
pub struct Transmisiones {
    linea: Option<(Hablante, &'static str)>,
    color: [f32; 3],
    duracion: f32,
    tiempo_en_pantalla: f32,
    descanso: f32,
}

impl Transmisiones {
    pub fn decir(&mut self, hablante: Hablante, texto: &'static str) {
        let color = match hablante {
            Hablante::Brujula => COLOR_DE_BRUJULA,
            Hablante::Ro => COLOR_DE_RO,
        };
        self.decir_con_color(hablante, texto, color);
    }

    fn decir_con_color(&mut self, hablante: Hablante, texto: &'static str, color: [f32; 3]) {
        self.color = color;
        self.linea = Some((hablante, texto));
        self.tiempo_en_pantalla = 0.0;
        let letras = texto.chars().count() as f32;
        self.duracion =
            (DURACION_BASE + DURACION_POR_LETRA * letras).clamp(DURACION_MINIMA, DURACION_MAXIMA);
    }

    pub fn reaccionar(&mut self, sucesos: &[Suceso]) {
        if self.linea.is_some() || self.descanso > 0.0 {
            return;
        }
        if let Some((texto, color)) = sucesos.iter().find_map(linea_para) {
            self.decir_con_color(Hablante::Brujula, texto, color);
        }
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.descanso = (self.descanso - delta).max(0.0);
        if self.linea.is_none() {
            return;
        }
        self.tiempo_en_pantalla += delta;
        if self.tiempo_en_pantalla >= self.duracion {
            self.linea = None;
            self.descanso = DESCANSO_ENTRE_LINEAS;
        }
    }

    pub fn hablante_en_pantalla(&self) -> Option<(Hablante, f32, [f32; 3])> {
        self.linea
            .map(|(hablante, _)| (hablante, self.tiempo_en_pantalla, self.color))
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let Some((hablante, texto)) = self.linea else {
            return;
        };
        let nombre = match hablante {
            Hablante::Brujula => "BRÚJULA",
            Hablante::Ro => "RO",
        };
        let [rojo, verde, azul] = self.color;
        let color = [rojo, verde, azul, 1.0];
        escena.escribir(Texto::centrado(nombre, LUGAR_DEL_NOMBRE, 0.036, color));
        escena.escribir(Texto::centrado(
            texto,
            LUGAR_DE_LA_LINEA,
            0.044,
            COLOR_DE_LA_LINEA,
        ));
    }
}

fn linea_para(suceso: &Suceso) -> Option<(&'static str, [f32; 3])> {
    match suceso {
        Suceso::SemillaRecogida => Some((LINEA_DE_SEMILLA, COLOR_DE_BRUJULA_CONTENTA)),
        Suceso::Sobrecalentamiento => {
            Some((LINEA_DE_SOBRECALENTAMIENTO, COLOR_DE_BRUJULA_EN_ALARMA))
        }
        Suceso::BidonRecogido => Some((LINEA_DE_BIDON, COLOR_DE_BRUJULA_CONTENTA)),
        _ => None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{
        DESCANSO_ENTRE_LINEAS, DURACION_MAXIMA, Hablante, LINEA_DE_SEMILLA, Transmisiones,
    };
    use crate::juego::sucesos::Suceso;

    fn texto(transmisiones: &Transmisiones) -> Option<&'static str> {
        transmisiones.linea.map(|(_, texto)| texto)
    }

    #[test]
    fn brujula_reacciona_una_vez_y_luego_descansa() {
        let mut transmisiones = Transmisiones::default();
        transmisiones.reaccionar(&[Suceso::Disparo]);
        assert!(texto(&transmisiones).is_none());
        transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
        assert_eq!(texto(&transmisiones), Some(LINEA_DE_SEMILLA));
        transmisiones.actualizar(DURACION_MAXIMA + 0.1);
        assert!(texto(&transmisiones).is_none());
        transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
        assert!(texto(&transmisiones).is_none());
        transmisiones.actualizar(DESCANSO_ENTRE_LINEAS + 0.1);
        transmisiones.reaccionar(&[Suceso::BidonRecogido]);
        assert!(texto(&transmisiones).is_some());
    }

    #[test]
    fn una_linea_del_guion_se_impone_y_dura_segun_su_largo() {
        let mut transmisiones = Transmisiones::default();
        transmisiones.reaccionar(&[Suceso::SemillaRecogida]);
        transmisiones.decir(Hablante::Ro, "Cuatro.");
        assert_eq!(transmisiones.linea, Some((Hablante::Ro, "Cuatro.")));
        transmisiones.actualizar(2.1);
        assert!(texto(&transmisiones).is_none());
    }
}
