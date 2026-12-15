use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};

use super::fuente::{COLUMNAS, FILAS_DE_ACENTO, FILAS_DE_LETRA, trazado_de};
use super::tablero::{escala_del_tablero, punto_del_tablero};

const AVANCE_POR_LETRA: f32 = 6.0;
const FILAS_POR_LETRA: f32 = (FILAS_DE_ACENTO + FILAS_DE_LETRA) as f32;
const FILAS_POR_LINEA: f32 = FILAS_POR_LETRA + 3.0;
const COLOR_DE_SOMBRA: [f32; 3] = [0.0, 0.0, 0.0];
const OPACIDAD_DE_SOMBRA: f32 = 0.75;
const ANCHO_HABITUAL: f32 = 1.7;
const ESPACIO_DURO: char = '\u{a0}';

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Alineacion {
    Izquierda,
    Centro,
}

#[derive(Clone)]
pub struct Texto {
    pub contenido: String,
    pub posicion: Vec2,
    pub alto: f32,
    pub ancho_maximo: f32,
    pub color: [f32; 4],
    pub alineacion: Alineacion,
    pub ancla: Option<Vec2>,
    pub en_el_mundo: Option<Vec3>,
}

struct Medidas {
    posicion: Vec2,
    alto: f32,
    ancho_maximo: f32,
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
            ancla: None,
            en_el_mundo: None,
        }
    }

    pub fn anclado(self, ancla: Vec2) -> Self {
        Self {
            ancla: Some(ancla),
            ..self
        }
    }

    pub fn sobre(self, lugar: Vec3) -> Self {
        Self {
            en_el_mundo: Some(lugar),
            ..self
        }
    }

    pub fn alineado(self, alineacion: Alineacion, ancho_maximo: f32) -> Self {
        Self {
            alineacion,
            ancho_maximo,
            ..self
        }
    }

    fn medidas(&self, aspecto: f32) -> Medidas {
        let Some(ancla) = self.ancla else {
            return Medidas {
                posicion: self.posicion,
                alto: self.alto,
                ancho_maximo: self.ancho_maximo,
            };
        };
        let escala = escala_del_tablero(aspecto);
        Medidas {
            posicion: punto_del_tablero(ancla, self.posicion, aspecto),
            alto: self.alto * escala,
            ancho_maximo: self.ancho_maximo * escala / aspecto,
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
        let separa = |letra: char| letra.is_whitespace() && letra != ESPACIO_DURO;
        for palabra in parrafo.split(separa).filter(|palabra| !palabra.is_empty()) {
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

pub fn situar_en_pantalla(textos: &[Texto], vista_proyeccion: Mat4) -> Vec<Texto> {
    textos
        .iter()
        .filter_map(|texto| {
            let Some(lugar) = texto.en_el_mundo else {
                return Some(texto.clone());
            };
            let recorte = vista_proyeccion * lugar.extend(1.0);
            (recorte.w > 0.01).then(|| Texto {
                posicion: Vec2::new(recorte.x, recorte.y) / recorte.w + texto.posicion,
                en_el_mundo: None,
                ..texto.clone()
            })
        })
        .collect()
}

pub fn trazar_textos(textos: &[Texto], aspecto: f32) -> Vec<VerticeDeTexto> {
    let mut vertices = Vec::new();
    for texto in textos {
        let medidas = texto.medidas(aspecto);
        let pixel = Vec2::new(
            medidas.alto / FILAS_POR_LETRA / aspecto,
            medidas.alto / FILAS_POR_LETRA,
        );
        let sombra = [
            COLOR_DE_SOMBRA[0],
            COLOR_DE_SOMBRA[1],
            COLOR_DE_SOMBRA[2],
            texto.color[3] * OPACIDAD_DE_SOMBRA,
        ];
        let corrida = Vec2::new(pixel.x, -pixel.y);
        let trazo = Trazo {
            contenido: &texto.contenido,
            alineacion: texto.alineacion,
            medidas: &medidas,
            pixel,
        };
        trazar_texto(&mut vertices, &trazo, corrida, sombra);
        trazar_texto(&mut vertices, &trazo, Vec2::ZERO, texto.color);
    }
    vertices
}

struct Trazo<'a> {
    contenido: &'a str,
    alineacion: Alineacion,
    medidas: &'a Medidas,
    pixel: Vec2,
}

fn trazar_texto(vertices: &mut Vec<VerticeDeTexto>, trazo: &Trazo, corrida: Vec2, color: [f32; 4]) {
    let pixel = trazo.pixel;
    let posicion = trazo.medidas.posicion;
    let ancho_de_letra = AVANCE_POR_LETRA * pixel.x;
    let letras_por_linea = ((trazo.medidas.ancho_maximo / ancho_de_letra) as usize).max(1);
    let lineas = partir_en_lineas(trazo.contenido, letras_por_linea);
    for (numero, linea) in lineas.iter().enumerate() {
        let ancho = (linea.chars().count() as f32 * AVANCE_POR_LETRA - 1.0) * pixel.x;
        let inicio = match trazo.alineacion {
            Alineacion::Izquierda => posicion.x,
            Alineacion::Centro => posicion.x - ancho * 0.5,
        };
        let techo = posicion.y - numero as f32 * FILAS_POR_LINEA * pixel.y;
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
    use super::{Alineacion, Texto, partir_en_lineas, situar_en_pantalla, trazar_textos};
    use glam::{Vec2, Vec3};

    #[test]
    fn un_texto_sobre_el_mundo_sigue_a_su_punto_y_se_oculta_detras() {
        let vista = glam::camera::rh::proj::directx::perspective(1.0, 1.5, 0.1, 500.0);
        let delante =
            Texto::centrado("A", Vec2::new(0.0, 0.1), 0.1, [1.0; 4]).sobre(Vec3::NEG_Z * 10.0);
        let detras = Texto::centrado("B", Vec2::ZERO, 0.1, [1.0; 4]).sobre(Vec3::Z * 10.0);
        let situados = situar_en_pantalla(&[delante, detras], vista);
        assert_eq!(situados.len(), 1);
        assert!((situados[0].posicion - Vec2::new(0.0, 0.1)).length() < 1e-4);
        assert!(situados[0].en_el_mundo.is_none());
    }

    #[test]
    fn parte_por_palabras_y_pasa_a_mayusculas() {
        let lineas = partir_en_lineas("Día perfecto para regar", 12);
        assert_eq!(lineas, vec!["DÍA PERFECTO", "PARA REGAR"]);
    }

    #[test]
    fn el_espacio_duro_no_parte_la_linea() {
        let lineas = partir_en_lineas("supervivencia: 3\u{a0}%.", 17);
        assert_eq!(lineas, vec!["SUPERVIVENCIA:", "3\u{a0}%."]);
    }

    #[test]
    fn el_salto_de_linea_se_respeta() {
        assert_eq!(partir_en_lineas("uno\ndos", 40), vec!["UNO", "DOS"]);
    }

    #[test]
    fn un_texto_anclado_se_mide_desde_su_borde() {
        let texto =
            Texto::centrado("A", Vec2::new(0.5, 0.25), 0.1, [1.0; 4]).anclado(Vec2::NEG_ONE);
        let medidas = texto.medidas(4.0 / 3.0);
        assert!((medidas.posicion.x - (-1.0 + 0.5 * 0.75 * 0.75)).abs() < 1e-5);
        assert!((medidas.posicion.y - (-1.0 + 0.25 * 0.75)).abs() < 1e-5);
        assert!((medidas.alto - 0.075).abs() < 1e-5);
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
            ancla: None,
            en_el_mundo: None,
        };
        assert_eq!(trazar_textos(&[texto], 1.5).len(), 4 * 6 * 2);
    }
}
