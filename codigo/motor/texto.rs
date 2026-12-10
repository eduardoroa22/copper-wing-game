use bytemuck::{Pod, Zeroable};
use glam::Vec2;

use super::fuente::{COLUMNAS, FILAS_DE_ACENTO, FILAS_DE_LETRA, trazado_de};

const AVANCE_POR_LETRA: f32 = 6.0;
const FILAS_POR_LETRA: f32 = (FILAS_DE_ACENTO + FILAS_DE_LETRA) as f32;
const FILAS_POR_LINEA: f32 = FILAS_POR_LETRA + 3.0;
const COLOR_DE_SOMBRA: [f32; 3] = [0.0, 0.0, 0.0];
const OPACIDAD_DE_SOMBRA: f32 = 0.75;
const ANCHO_HABITUAL: f32 = 1.7;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Alineacion {
    Izquierda,
    Centro,
}

pub struct Texto {
    pub contenido: String,
    pub posicion: Vec2,
    pub alto: f32,
    pub ancho_maximo: f32,
    pub color: [f32; 4],
    pub alineacion: Alineacion,
}

impl Texto {
    pub fn centrado(contenido: &str, posicion: Vec2, alto: f32, color: [f32; 4]) -> Self {
        Self {
            contenido: contenido.to_string(),
            posicion,
            alto,
            ancho_maximo: ANCHO_HABITUAL,
            color,
            alineacion: Alineacion::Centro,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct VerticeDeTexto {
    posicion: [f32; 2],
    color: [f32; 4],
}

pub fn partir_en_lineas(contenido: &str, letras_por_linea: usize) -> Vec<String> {
    let mut lineas = Vec::new();
    for parrafo in contenido.to_uppercase().split('\n') {
        let mut linea = String::new();
        for palabra in parrafo.split_whitespace() {
            let ocupadas = linea.chars().count() + palabra.chars().count();
            if !linea.is_empty() && ocupadas + 1 > letras_por_linea {
                lineas.push(std::mem::take(&mut linea));
            }
            if !linea.is_empty() {
                linea.push(' ');
            }
            linea.push_str(palabra);
        }
        lineas.push(linea);
    }
    lineas
}

pub fn trazar_textos(textos: &[Texto], aspecto: f32) -> Vec<VerticeDeTexto> {
    let mut vertices = Vec::new();
    for texto in textos {
        let pixel = Vec2::new(
            texto.alto / FILAS_POR_LETRA / aspecto,
            texto.alto / FILAS_POR_LETRA,
        );
        let sombra = [
            COLOR_DE_SOMBRA[0],
            COLOR_DE_SOMBRA[1],
            COLOR_DE_SOMBRA[2],
            texto.color[3] * OPACIDAD_DE_SOMBRA,
        ];
        let corrida = Vec2::new(pixel.x, -pixel.y);
        trazar_texto(&mut vertices, texto, pixel, corrida, sombra);
        trazar_texto(&mut vertices, texto, pixel, Vec2::ZERO, texto.color);
    }
    vertices
}

fn trazar_texto(
    vertices: &mut Vec<VerticeDeTexto>,
    texto: &Texto,
    pixel: Vec2,
    corrida: Vec2,
    color: [f32; 4],
) {
    let ancho_de_letra = AVANCE_POR_LETRA * pixel.x;
    let letras_por_linea = ((texto.ancho_maximo / ancho_de_letra) as usize).max(1);
    let lineas = partir_en_lineas(&texto.contenido, letras_por_linea);
    for (numero, linea) in lineas.iter().enumerate() {
        let ancho = linea.chars().count() as f32 * ancho_de_letra;
        let inicio = match texto.alineacion {
            Alineacion::Izquierda => texto.posicion.x,
            Alineacion::Centro => texto.posicion.x - ancho * 0.5,
        };
        let techo = texto.posicion.y - numero as f32 * FILAS_POR_LINEA * pixel.y;
        for (puesto, caracter) in linea.chars().enumerate() {
            let esquina = Vec2::new(inicio + puesto as f32 * ancho_de_letra, techo) + corrida;
            trazar_letra(vertices, caracter, esquina, pixel, color);
        }
    }
}

fn trazar_letra(
    vertices: &mut Vec<VerticeDeTexto>,
    caracter: char,
    esquina: Vec2,
    pixel: Vec2,
    color: [f32; 4],
) {
    let trazado = trazado_de(caracter);
    let filas = trazado.acento.iter().chain(trazado.letra.iter());
    for (fila, encendidos) in filas.enumerate() {
        for columna in 0..COLUMNAS {
            if encendidos & (1 << (COLUMNAS - 1 - columna)) == 0 {
                continue;
            }
            let izquierda = esquina.x + columna as f32 * pixel.x;
            let arriba = esquina.y - fila as f32 * pixel.y;
            agregar_cuadro(vertices, Vec2::new(izquierda, arriba), pixel, color);
        }
    }
}

fn agregar_cuadro(vertices: &mut Vec<VerticeDeTexto>, esquina: Vec2, pixel: Vec2, color: [f32; 4]) {
    let (izquierda, arriba) = (esquina.x, esquina.y);
    let (derecha, abajo) = (esquina.x + pixel.x, esquina.y - pixel.y);
    let esquinas = [
        [izquierda, arriba],
        [izquierda, abajo],
        [derecha, abajo],
        [izquierda, arriba],
        [derecha, abajo],
        [derecha, arriba],
    ];
    vertices.extend(esquinas.iter().map(|posicion| VerticeDeTexto {
        posicion: *posicion,
        color,
    }));
}

#[cfg(test)]
mod pruebas {
    use super::{Alineacion, Texto, partir_en_lineas, trazar_textos};
    use glam::Vec2;

    #[test]
    fn parte_por_palabras_y_pasa_a_mayusculas() {
        let lineas = partir_en_lineas("Día perfecto para regar", 12);
        assert_eq!(lineas, vec!["DÍA PERFECTO", "PARA REGAR"]);
    }

    #[test]
    fn el_salto_de_linea_se_respeta() {
        assert_eq!(partir_en_lineas("uno\ndos", 40), vec!["UNO", "DOS"]);
    }

    #[test]
    fn un_punto_dibuja_cuatro_pixeles_con_su_sombra() {
        let texto = Texto {
            contenido: ".".to_string(),
            posicion: Vec2::ZERO,
            alto: 0.1,
            ancho_maximo: 1.0,
            color: [1.0; 4],
            alineacion: Alineacion::Centro,
        };
        assert_eq!(trazar_textos(&[texto], 1.5).len(), 4 * 6 * 2);
    }
}
