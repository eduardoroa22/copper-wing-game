use glam::Vec2;

use super::contrato::PasoDeIncursion;
use crate::juego::sucesos::Suceso;
use crate::motor::{Alineacion, Escena, Secuestro, Texto};
use crate::utilidades::avance_entre;

pub const RENGLONES_DEL_ANEXO: &str = "AVISO 7-B · ANEXO 3:\nPRESIÓN DE CARGA COMPROMETIDA.\nEXPULSIÓN AUTOMÁTICA EN CURSO.\nGRACIAS POR SU PACIENCIA.";
pub const CABECERA_DEL_ANEXO: &str = "TRANS. PRIORITARIA // EXPEDIENTE 7-B";
pub const DURACION_DEL_ANEXO: f32 = 3.6;
const FIN_DE_LA_INTERFERENCIA: f32 = 0.15;
const INICIO_DE_LA_CABECERA: f32 = 0.15;
const LETRAS_POR_SEGUNDO_EN_LA_CABECERA: f32 = 80.0;
const INICIO_DEL_CUERPO: f32 = 0.42;
const LETRAS_POR_SEGUNDO: f32 = 46.0;
const INICIO_DE_LA_SALIDA: f32 = 3.25;
const PARPADEOS_DEL_CURSOR_POR_SEGUNDO: f32 = 3.0;
const CURSOR: char = '█';
const ALTURA_DEL_PANEL: f32 = 0.58;
const ESCALA_DEL_PANEL: f32 = 0.62;
const LUGAR_DE_LA_CABECERA: Vec2 = Vec2::new(-1.04, 0.3344);
const LUGAR_DEL_CUERPO: Vec2 = Vec2::new(-1.0, 0.235);
const ALTO_DE_LA_CABECERA: f32 = 0.045;
const ALTO_DEL_CUERPO: f32 = 0.085;
const ANCHO_DE_RENGLON: f32 = 4.0;
const COLOR_DE_LA_CABECERA: [f32; 3] = [0.93, 0.90, 0.78];
const COLOR_DEL_CUERPO: [f32; 3] = [1.0, 0.16, 0.10];

#[derive(Default)]
pub struct AvisoAnexoTres {
    tiempo: Option<f32>,
}

impl AvisoAnexoTres {
    pub fn activar(&mut self) {
        self.tiempo = Some(0.0);
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        let Some(tiempo) = &mut self.tiempo else {
            return;
        };
        let antes = *tiempo;
        *tiempo += paso.delta;
        let ahora = *tiempo;
        let teclas = teclas_entre(antes, ahora);
        paso.sucesos
            .extend(std::iter::repeat_n(Suceso::Teletipo, teclas));
        if ahora >= DURACION_DEL_ANEXO {
            self.tiempo = None;
        }
    }

    pub fn secuestro(&self) -> Option<Secuestro> {
        let tiempo = self.tiempo?;
        let entrada = 1.0 - avance_entre(tiempo, 0.0, FIN_DE_LA_INTERFERENCIA);
        let salida = avance_entre(tiempo, INICIO_DE_LA_SALIDA, DURACION_DEL_ANEXO);
        Some(Secuestro {
            tiempo,
            opacidad: 1.0 - salida,
            interferencia: entrada.max(salida),
            compacto: true,
        })
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let Some(secuestro) = self.secuestro() else {
            return;
        };
        let tiempo = secuestro.tiempo;
        let cabecera = escritas(
            CABECERA_DEL_ANEXO,
            tiempo,
            INICIO_DE_LA_CABECERA,
            LETRAS_POR_SEGUNDO_EN_LA_CABECERA,
        );
        escena.escribir(renglon(
            cabecera,
            LUGAR_DE_LA_CABECERA,
            ALTO_DE_LA_CABECERA,
            COLOR_DE_LA_CABECERA,
            secuestro.opacidad,
        ));
        if tiempo < INICIO_DEL_CUERPO {
            return;
        }
        let cuerpo = escritas(
            RENGLONES_DEL_ANEXO,
            tiempo,
            INICIO_DEL_CUERPO,
            LETRAS_POR_SEGUNDO,
        );
        let parpadeo = (tiempo * PARPADEOS_DEL_CURSOR_POR_SEGUNDO).fract() < 0.5;
        let mut contenido = cuerpo.to_string();
        if parpadeo || cuerpo.len() < RENGLONES_DEL_ANEXO.len() {
            contenido.push(CURSOR);
        }
        escena.escribir(renglon(
            &contenido,
            LUGAR_DEL_CUERPO,
            ALTO_DEL_CUERPO,
            COLOR_DEL_CUERPO,
            secuestro.opacidad,
        ));
    }
}

pub fn letras_escritas(tiempo: f32, inicio: f32, ritmo: f32, total: usize) -> usize {
    (((tiempo - inicio) * ritmo).max(0.0) as usize).min(total)
}

pub fn escritas(texto: &str, tiempo: f32, inicio: f32, ritmo: f32) -> &str {
    let letras = letras_escritas(tiempo, inicio, ritmo, texto.chars().count());
    let corte = texto
        .char_indices()
        .nth(letras)
        .map_or(texto.len(), |(indice, _)| indice);
    &texto[..corte]
}

fn sonoras(texto: &str) -> usize {
    texto.chars().filter(|letra| !letra.is_whitespace()).count()
}

fn sonoras_en(tiempo: f32) -> usize {
    let cabecera = escritas(
        CABECERA_DEL_ANEXO,
        tiempo,
        INICIO_DE_LA_CABECERA,
        LETRAS_POR_SEGUNDO_EN_LA_CABECERA,
    );
    let cuerpo = escritas(
        RENGLONES_DEL_ANEXO,
        tiempo,
        INICIO_DEL_CUERPO,
        LETRAS_POR_SEGUNDO,
    );
    sonoras(cabecera) + sonoras(cuerpo)
}

pub fn teclas_entre(antes: f32, ahora: f32) -> usize {
    sonoras_en(ahora).saturating_sub(sonoras_en(antes))
}

pub fn lugar_en_pantalla(lugar_en_el_panel: Vec2) -> Vec2 {
    Vec2::new(0.0, ALTURA_DEL_PANEL) + lugar_en_el_panel * ESCALA_DEL_PANEL
}

fn renglon(contenido: &str, lugar: Vec2, alto: f32, color: [f32; 3], opacidad: f32) -> Texto {
    Texto::centrado(
        contenido,
        lugar_en_pantalla(lugar),
        alto * ESCALA_DEL_PANEL,
        [color[0], color[1], color[2], opacidad],
    )
    .alineado(Alineacion::Izquierda, ANCHO_DE_RENGLON)
    .anclado(Vec2::ZERO)
}
