mod actuacion_de_ro;
mod aviso;
mod brujula;
mod cajas;
mod camaras;
mod despegue;
mod farol;
mod guion;
mod herramientas;
mod planos;
mod polvo_dorado;
mod puestos;
mod ruidos;
mod sombras;
mod taller;
mod vinetas;

use glam::Vec2;

use self::aviso::{
    DURACION_DEL_SECUESTRO, escribir_aviso, oscuridad_del_velo, secuestro_en, teclas_entre,
};
use self::guion::{
    AYUDA_PARA_SALTAR, DURACION_TOTAL, INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA, INICIO_DEL_AVISO,
    INICIO_DEL_CIERRE, INICIO_DEL_TITULO, TITULO, Voz, linea_en, pistas_entre,
};
pub use self::ruidos::{sonido_de_la_llave, sonido_del_teletipo};
use self::taller::Taller;
use super::ambiente::ambiente_de_verdeluz;
use super::campo_de_silos::CampoDeSilos;
use super::modelos::Modelos;
use super::sucesos::Suceso;
use crate::motor::{Alineacion, Almacen, Entrada, Escena, Ilustracion, Interfaz, Tecla, Texto};
use crate::utilidades::{Resultado, avance_entre};

const TECLAS_PARA_SALTAR: [Tecla; 2] = [Tecla::Space, Tecla::Enter];
const VARIABLE_DE_INICIO: &str = "COPPER_WING_CINEMATICA_DESDE";
const VARIABLE_DE_PAUSA: &str = "COPPER_WING_CINEMATICA_QUIETA";
const COLOR_DE_BRUJULA: [f32; 3] = [1.0, 0.75, 0.25];
const COLOR_DE_RO: [f32; 3] = [0.35, 0.9, 0.82];
const COLOR_DEL_DIALOGO: [f32; 3] = [0.95, 0.92, 0.82];
const COLOR_DEL_TITULO: [f32; 3] = [0.95, 0.6, 0.3];
const COLOR_DE_LA_SOMBRA: [f32; 3] = [0.02, 0.02, 0.07];
const FRANJAS: f32 = 0.24;
const ALTURA_DEL_LOGO: f32 = 0.42;
const ANCHO_DEL_LOGO: f32 = 1.95;
const AJUSTE_DEL_GIGANTE: Vec2 = Vec2::new(0.06, -0.16);
const OSCURIDAD_DE_LA_SOMBRA: f32 = 0.2;
const OSCURIDAD_DE_LA_LLEGADA: f32 = 0.15;
const DISTANCIA_DE_NIEBLA: f32 = 1100.0;
const TECLAZOS_POR_CUADRO: usize = 2;
const TORMENTA: [(f32, f32); 6] = [
    (INICIO_DE_LA_SOMBRA, 0.0),
    (INICIO_DE_LA_SOMBRA + 4.0, 0.85),
    (INICIO_DE_LA_LLEGADA, 0.85),
    (INICIO_DE_LA_LLEGADA + 1.0, 1.0),
    (61.0, 1.0),
    (62.0, 0.9),
];

pub struct Reparto {
    pub modelos: Modelos,
    pub taller: Taller,
    pub silos: CampoDeSilos,
}

pub struct Cinematica {
    reparto: Reparto,
    tiempo: f32,
    quieta: bool,
}

#[cfg(debug_assertions)]
fn ajuste_de_depuracion() -> (f32, bool) {
    let inicio = std::env::var(VARIABLE_DE_INICIO)
        .ok()
        .and_then(|valor| valor.trim().replace(',', ".").parse().ok())
        .unwrap_or(0.0);
    (inicio, std::env::var_os(VARIABLE_DE_PAUSA).is_some())
}

#[cfg(not(debug_assertions))]
fn ajuste_de_depuracion() -> (f32, bool) {
    let _ = (VARIABLE_DE_INICIO, VARIABLE_DE_PAUSA);
    (0.0, false)
}

pub fn tormenta(tiempo: f32) -> f32 {
    TORMENTA
        .windows(2)
        .find(|pareja| tiempo < pareja[1].0)
        .map_or(TORMENTA[TORMENTA.len() - 1].1, |pareja| {
            let (desde, inicial) = pareja[0];
            let (hasta, ultimo) = pareja[1];
            inicial + (ultimo - inicial) * avance_entre(tiempo, desde, hasta)
        })
}

impl Cinematica {
    pub fn crear(almacen: &mut Almacen, modelos: Modelos) -> Resultado<Self> {
        let (tiempo, quieta) = ajuste_de_depuracion();
        Ok(Self {
            reparto: Reparto {
                modelos,
                taller: Taller::crear(almacen),
                silos: CampoDeSilos::nuevo(),
            },
            tiempo,
            quieta,
        })
    }

    pub fn arranca_directo() -> bool {
        cfg!(debug_assertions) && std::env::var_os(VARIABLE_DE_INICIO).is_some()
    }

    pub fn actualizar(&mut self, entrada: &Entrada, delta: f32) -> Vec<Suceso> {
        let antes = self.tiempo;
        if !self.quieta {
            self.tiempo += delta;
        }
        if TECLAS_PARA_SALTAR
            .iter()
            .any(|tecla| entrada.fue_pulsada(*tecla))
        {
            self.tiempo = DURACION_TOTAL;
            return Vec::new();
        }
        let mut sucesos = pistas_entre(antes, self.tiempo);
        let teclazos = teclas_entre(antes - INICIO_DEL_AVISO, self.tiempo - INICIO_DEL_AVISO);
        sucesos.extend(std::iter::repeat_n(
            Suceso::Teletipo,
            teclazos.min(TECLAZOS_POR_CUADRO),
        ));
        sucesos
    }

    pub fn reiniciar(&mut self) {
        self.tiempo = ajuste_de_depuracion().0;
    }

    pub fn termino(&self) -> bool {
        self.tiempo >= DURACION_TOTAL
    }

    pub fn componer(&self, escena: &mut Escena) {
        let tiempo = self.tiempo;
        let vineta = vinetas::vineta_en(&self.reparto.modelos.laminas, tiempo);
        escena.ambiente = ambiente_de_verdeluz();
        escena.ambiente.distancia_de_niebla = DISTANCIA_DE_NIEBLA;
        escena.ambiente.tormenta = tormenta(tiempo);
        let desde_el_aviso = tiempo - INICIO_DEL_AVISO;
        let en_el_aviso = (0.0..DURACION_DEL_SECUESTRO).contains(&desde_el_aviso);
        escena.interfaz = Interfaz {
            oculta_indicadores: true,
            franjas_de_cine: if vineta.is_some() { 0.0 } else { FRANJAS },
            velo: self.velo(),
            secuestro: en_el_aviso.then(|| secuestro_en(desde_el_aviso)),
            ..Interfaz::default()
        };
        planos::componer_plano(escena, &self.reparto, tiempo);
        let laminas = &self.reparto.modelos.laminas;
        if tiempo < INICIO_DE_LA_SOMBRA {
            laminas.poner_gigante_gaseoso(escena, AJUSTE_DEL_GIGANTE);
        }
        if let Some(vineta) = vineta {
            escena.mostrar(vineta);
        }
        if en_el_aviso {
            escribir_aviso(escena, desde_el_aviso);
        }
        self.escribir_textos(escena);
    }

    fn velo(&self) -> [f32; 4] {
        let tiempo = self.tiempo;
        let apertura = 1.0 - avance_entre(tiempo, 0.0, 2.5);
        let cierre = avance_entre(tiempo, INICIO_DEL_CIERRE, DURACION_TOTAL);
        let sombra = avance_entre(tiempo, INICIO_DE_LA_SOMBRA, INICIO_DE_LA_SOMBRA + 4.0)
            * OSCURIDAD_DE_LA_SOMBRA;
        let desde_el_aviso = tiempo - INICIO_DEL_AVISO;
        let aviso = if (0.0..DURACION_DEL_SECUESTRO).contains(&desde_el_aviso) {
            oscuridad_del_velo(desde_el_aviso)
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
        if tiempo >= INICIO_DEL_TITULO {
            let opacidad = avance_entre(tiempo, INICIO_DEL_TITULO, INICIO_DEL_TITULO + 1.0);
            match self
                .reparto
                .modelos
                .laminas
                .logo(ALTURA_DEL_LOGO, ANCHO_DEL_LOGO)
            {
                Some(logo) => escena.mostrar(Ilustracion { opacidad, ..logo }),
                None => escena.escribir(texto(
                    TITULO,
                    Vec2::new(0.0, ALTURA_DEL_LOGO),
                    0.26,
                    COLOR_DEL_TITULO,
                    opacidad,
                )),
            }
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
    Texto::centrado(
        contenido,
        posicion,
        alto,
        [color[0], color[1], color[2], opacidad],
    )
}
