mod guion;
mod planos;

use glam::Vec2;

use self::guion::{
    AVISO, AYUDA_PARA_SALTAR, DURACION_TOTAL, INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA,
    INICIO_DEL_AVISO, INICIO_DEL_CIERRE, INICIO_DEL_TITULO, TITULO, Voz, linea_en, pistas_entre,
};
use super::ambiente::ambiente_de_verdeluz;
use super::campo_de_silos::CampoDeSilos;
use super::modelos::Modelos;
use super::sucesos::Suceso;
use crate::motor::{Alineacion, Almacen, Entrada, Escena, IdModelo, Interfaz, Tecla, Texto};
use crate::utilidades::{Resultado, avance_entre};

const TECLAS_PARA_SALTAR: [Tecla; 2] = [Tecla::Space, Tecla::Enter];
const TIEMPO_INICIAL: f32 = 0.0;
const COLOR_DE_TERRAZA: [u8; 3] = [86, 132, 78];
const COLOR_DE_BRUJULA: [f32; 3] = [1.0, 0.75, 0.25];
const COLOR_DE_RO: [f32; 3] = [0.35, 0.9, 0.82];
const COLOR_DEL_DIALOGO: [f32; 3] = [0.95, 0.92, 0.82];
const COLOR_DEL_AVISO: [f32; 3] = [1.0, 0.16, 0.1];
const COLOR_DEL_TITULO: [f32; 3] = [0.95, 0.6, 0.3];
const COLOR_DE_LA_SOMBRA: [f32; 3] = [0.02, 0.02, 0.07];
const FRANJAS: f32 = 0.24;
const OSCURIDAD_DE_LA_SOMBRA: f32 = 0.5;
const OSCURIDAD_DEL_AVISO: f32 = 0.86;
const OSCURIDAD_DE_LA_LLEGADA: f32 = 0.3;

pub struct Reparto {
    pub modelos: Modelos,
    pub ro: IdModelo,
    pub brujula: IdModelo,
    pub terraza: IdModelo,
    pub silos: CampoDeSilos,
}

pub struct Cinematica {
    reparto: Reparto,
    tiempo: f32,
}

impl Cinematica {
    pub fn crear(almacen: &mut Almacen, modelos: Modelos) -> Resultado<Self> {
        Ok(Self {
            reparto: Reparto {
                modelos,
                ro: almacen.cargar_modelo("ro_piloto.glb")?,
                brujula: almacen.cargar_modelo("brujula.glb")?,
                terraza: almacen.crear_caja(COLOR_DE_TERRAZA),
                silos: CampoDeSilos::nuevo(),
            },
            tiempo: TIEMPO_INICIAL,
        })
    }

    pub fn actualizar(&mut self, entrada: &Entrada, delta: f32) -> Vec<Suceso> {
        let antes = self.tiempo;
        self.tiempo += delta;
        if TECLAS_PARA_SALTAR
            .iter()
            .any(|tecla| entrada.fue_pulsada(*tecla))
        {
            self.tiempo = DURACION_TOTAL;
            return Vec::new();
        }
        pistas_entre(antes, self.tiempo)
    }

    pub fn termino(&self) -> bool {
        self.tiempo >= DURACION_TOTAL
    }

    pub fn componer(&self, escena: &mut Escena) {
        escena.ambiente = ambiente_de_verdeluz();
        escena.interfaz = Interfaz {
            oculta_indicadores: true,
            franjas_de_cine: FRANJAS,
            velo: self.velo(),
            ..Interfaz::default()
        };
        planos::componer_plano(escena, &self.reparto, self.tiempo);
        self.escribir_textos(escena);
    }

    fn velo(&self) -> [f32; 4] {
        let tiempo = self.tiempo;
        let apertura = 1.0 - avance_entre(tiempo, 0.0, 2.5);
        let cierre = avance_entre(tiempo, INICIO_DEL_CIERRE, DURACION_TOTAL);
        let sombra = avance_entre(tiempo, INICIO_DE_LA_SOMBRA, INICIO_DE_LA_SOMBRA + 4.0)
            * OSCURIDAD_DE_LA_SOMBRA;
        let aviso = if (INICIO_DEL_AVISO..INICIO_DE_LA_LLEGADA).contains(&tiempo) {
            OSCURIDAD_DEL_AVISO
        } else {
            0.0
        };
        let llegada = if tiempo >= INICIO_DE_LA_LLEGADA {
            OSCURIDAD_DE_LA_LLEGADA
        } else {
            sombra
        };
        let opacidad = apertura.max(cierre).max(aviso).max(llegada);
        let [rojo, verde, azul] = COLOR_DE_LA_SOMBRA;
        [rojo, verde, azul, opacidad]
    }

    fn escribir_textos(&self, escena: &mut Escena) {
        let tiempo = self.tiempo;
        if tiempo < 6.0 {
            let opacidad = 1.0 - avance_entre(tiempo, 4.5, 6.0);
            let ayuda = texto(
                AYUDA_PARA_SALTAR,
                Vec2::new(0.6, 0.9),
                0.035,
                [0.8; 3],
                opacidad,
            );
            escena.escribir(Texto {
                alineacion: Alineacion::Izquierda,
                ..ayuda
            });
        }
        if (INICIO_DEL_AVISO..INICIO_DE_LA_LLEGADA).contains(&tiempo) {
            let parpadeo = 0.8 + 0.2 * (tiempo * 6.0).sin();
            escena.escribir(texto(
                AVISO,
                Vec2::new(0.0, 0.42),
                0.075,
                COLOR_DEL_AVISO,
                parpadeo,
            ));
        }
        if tiempo >= INICIO_DEL_TITULO {
            let opacidad = avance_entre(tiempo, INICIO_DEL_TITULO, INICIO_DEL_TITULO + 1.0);
            escena.escribir(texto(
                TITULO,
                Vec2::new(0.0, 0.2),
                0.26,
                COLOR_DEL_TITULO,
                opacidad,
            ));
        }
        if let Some(linea) = linea_en(tiempo) {
            let (nombre, color) = match linea.voz {
                Voz::Brujula => ("BRÚJULA", COLOR_DE_BRUJULA),
                Voz::Ro => ("RO", COLOR_DE_RO),
            };
            escena.escribir(texto(nombre, Vec2::new(0.0, -0.76), 0.04, color, 1.0));
            escena.escribir(texto(
                linea.texto,
                Vec2::new(0.0, -0.84),
                0.05,
                COLOR_DEL_DIALOGO,
                1.0,
            ));
        }
    }
}

fn texto(contenido: &str, posicion: Vec2, alto: f32, color: [f32; 3], opacidad: f32) -> Texto {
    Texto {
        contenido: contenido.to_string(),
        posicion,
        alto,
        ancho_maximo: 1.7,
        color: [color[0], color[1], color[2], opacidad],
        alineacion: Alineacion::Centro,
    }
}
