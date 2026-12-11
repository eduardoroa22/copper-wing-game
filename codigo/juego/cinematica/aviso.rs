use glam::Vec2;

use super::guion::{AVISO, CABECERA_DEL_AVISO};
use crate::motor::{Alineacion, Escena, Secuestro, Texto};
use crate::utilidades::avance_entre;

pub const DURACION_DEL_SECUESTRO: f32 = 12.0;
const FIN_DE_LA_INTERFERENCIA: f32 = 0.15;
const FIN_DEL_VELO: f32 = 0.5;
const INICIO_DE_LA_CABECERA: f32 = 0.2;
const LETRAS_POR_SEGUNDO_EN_LA_CABECERA: f32 = 80.0;
const INICIO_DEL_CUERPO: f32 = 0.6;
const LETRAS_POR_SEGUNDO: f32 = 21.0;
const PAUSA_ANTES_DEL_CIERRE: f32 = 0.3;
const LETRAS_POR_SEGUNDO_EN_EL_CIERRE: f32 = 8.0;
const INICIO_DE_LA_SALIDA: f32 = 11.8;
const OSCURIDAD_DEL_VELO: f32 = 0.86;
const PARPADEOS_DEL_CURSOR_POR_SEGUNDO: f32 = 2.0;
const CURSOR: char = '█';
const ANCLA_DEL_PANEL: Vec2 = Vec2::ZERO;
const LUGAR_DE_LA_CABECERA: Vec2 = Vec2::new(-1.04, 0.3344);
const LUGAR_DEL_CUERPO: Vec2 = Vec2::new(-1.04, 0.22);
const ALTO_DE_LA_CABECERA: f32 = 0.04;
const ALTO_DEL_CUERPO: f32 = 0.062;
const ANCHO_DE_RENGLON: f32 = 4.0;
const COLOR_DE_LA_CABECERA: [f32; 3] = [0.93, 0.90, 0.78];
const COLOR_DEL_CUERPO: [f32; 3] = [1.0, 0.16, 0.10];

pub fn secuestro_en(tiempo: f32) -> Secuestro {
    let entrada = 1.0 - avance_entre(tiempo, 0.0, FIN_DE_LA_INTERFERENCIA);
    let salida = avance_entre(tiempo, INICIO_DE_LA_SALIDA, DURACION_DEL_SECUESTRO);
    Secuestro {
        tiempo,
        opacidad: 1.0 - salida,
        interferencia: entrada.max(salida),
        compacto: false,
    }
}

pub fn oscuridad_del_velo(tiempo: f32) -> f32 {
    let entrada = avance_entre(tiempo, FIN_DE_LA_INTERFERENCIA, FIN_DEL_VELO);
    let salida = avance_entre(tiempo, INICIO_DE_LA_SALIDA, DURACION_DEL_SECUESTRO);
    OSCURIDAD_DEL_VELO * entrada * (1.0 - salida)
}

fn letras_de(texto: &str) -> usize {
    texto.chars().filter(|letra| *letra != '\n').count()
}

fn letras_hasta_el_cierre() -> usize {
    let cierre = AVISO.rsplit('\n').next().unwrap_or_default();
    letras_de(AVISO) - letras_de(cierre)
}

fn inicio_del_cierre() -> f32 {
    INICIO_DEL_CUERPO
        + letras_hasta_el_cierre() as f32 / LETRAS_POR_SEGUNDO
        + PAUSA_ANTES_DEL_CIERRE
}

pub fn fin_de_la_escritura() -> f32 {
    let cierre = letras_de(AVISO) - letras_hasta_el_cierre();
    inicio_del_cierre() + cierre as f32 / LETRAS_POR_SEGUNDO_EN_EL_CIERRE
}

fn escritas(tiempo: f32, inicio: f32, ritmo: f32, total: usize) -> usize {
    (((tiempo - inicio) * ritmo).max(0.0) as usize).min(total)
}

pub fn letras_visibles_de_la_cabecera(tiempo: f32) -> usize {
    escritas(
        tiempo,
        INICIO_DE_LA_CABECERA,
        LETRAS_POR_SEGUNDO_EN_LA_CABECERA,
        letras_de(CABECERA_DEL_AVISO),
    )
}

pub fn letras_visibles(tiempo: f32) -> usize {
    let hasta_el_cierre = letras_hasta_el_cierre();
    let cuerpo = escritas(
        tiempo,
        INICIO_DEL_CUERPO,
        LETRAS_POR_SEGUNDO,
        hasta_el_cierre,
    );
    let cierre = escritas(
        tiempo,
        inicio_del_cierre(),
        LETRAS_POR_SEGUNDO_EN_EL_CIERRE,
        letras_de(AVISO) - hasta_el_cierre,
    );
    cuerpo + cierre
}

pub fn recortar(texto: &str, letras: usize) -> String {
    let mut restantes = letras;
    let mut recortado = String::new();
    for letra in texto.chars() {
        if letra == '\n' {
            recortado.push(letra);
            continue;
        }
        if restantes == 0 {
            break;
        }
        recortado.push(letra);
        restantes -= 1;
    }
    recortado.trim_end_matches('\n').to_string()
}

fn sonoras(texto: &str, letras: usize) -> usize {
    recortar(texto, letras)
        .chars()
        .filter(|letra| !letra.is_whitespace())
        .count()
}

pub fn teclas_entre(antes: f32, ahora: f32) -> usize {
    let cabecera = |tiempo| sonoras(CABECERA_DEL_AVISO, letras_visibles_de_la_cabecera(tiempo));
    let cuerpo = |tiempo| sonoras(AVISO, letras_visibles(tiempo));
    (cabecera(ahora) + cuerpo(ahora)).saturating_sub(cabecera(antes) + cuerpo(antes))
}

fn con_cursor(texto: String, tiempo: f32) -> String {
    let encendido =
        tiempo < fin_de_la_escritura() || (tiempo * PARPADEOS_DEL_CURSOR_POR_SEGUNDO).fract() < 0.5;
    if encendido {
        texto + &CURSOR.to_string()
    } else {
        texto
    }
}

fn renglon(contenido: String, lugar: Vec2, alto: f32, color: [f32; 3], opacidad: f32) -> Texto {
    Texto::centrado(
        &contenido,
        lugar,
        alto,
        [color[0], color[1], color[2], opacidad],
    )
    .alineado(Alineacion::Izquierda, ANCHO_DE_RENGLON)
    .anclado(ANCLA_DEL_PANEL)
}

pub fn escribir_aviso(escena: &mut Escena, tiempo: f32) {
    let opacidad = secuestro_en(tiempo).opacidad;
    let cabecera = recortar(CABECERA_DEL_AVISO, letras_visibles_de_la_cabecera(tiempo));
    escena.escribir(renglon(
        cabecera,
        LUGAR_DE_LA_CABECERA,
        ALTO_DE_LA_CABECERA,
        COLOR_DE_LA_CABECERA,
        opacidad,
    ));
    if tiempo < INICIO_DEL_CUERPO {
        return;
    }
    let cuerpo = con_cursor(recortar(AVISO, letras_visibles(tiempo)), tiempo);
    escena.escribir(renglon(
        cuerpo,
        LUGAR_DEL_CUERPO,
        ALTO_DEL_CUERPO,
        COLOR_DEL_CUERPO,
        opacidad,
    ));
}

#[cfg(test)]
mod pruebas {
    use super::{
        AVISO, DURACION_DEL_SECUESTRO, INICIO_DE_LA_SALIDA, fin_de_la_escritura, letras_de,
        letras_visibles, recortar, teclas_entre,
    };

    #[test]
    fn el_aviso_escrito_entero_es_el_del_guion() {
        let todas = letras_visibles(DURACION_DEL_SECUESTRO);
        assert_eq!(todas, letras_de(AVISO));
        assert_eq!(recortar(AVISO, todas), AVISO);
    }

    #[test]
    fn se_termina_de_escribir_antes_de_la_salida() {
        assert!(fin_de_la_escritura() < INICIO_DE_LA_SALIDA - 3.0);
        assert!(fin_de_la_escritura() > 7.0);
    }

    #[test]
    fn recortar_no_parte_las_letras_de_varios_bytes() {
        assert_eq!(recortar("AÓ·B", 2), "AÓ");
        assert_eq!(recortar("AB\n\nCD", 3), "AB\n\nC");
        assert_eq!(recortar("AB\n\nCD", 2), "AB");
    }

    #[test]
    fn cada_letra_suena_una_vez_y_los_espacios_no() {
        let mut total = 0;
        let mut antes = 0.0;
        while antes < DURACION_DEL_SECUESTRO {
            let ahora = antes + 1.0 / 60.0;
            total += teclas_entre(antes, ahora);
            antes = ahora;
        }
        let sonoras = |texto: &str| texto.chars().filter(|l| !l.is_whitespace()).count();
        assert_eq!(total, sonoras(AVISO) + sonoras(super::CABECERA_DEL_AVISO));
    }
}
