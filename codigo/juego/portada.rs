use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::ambiente::ambiente_de_verdeluz;
use super::campo_de_silos::CampoDeSilos;
use super::cosechadora::Cosechadora;
use super::modelos::Modelos;
use super::propulsor::{Empuje, Tobera, componer_tobera, muestras_para};
use crate::motor::{
    Camara, Entrada, Escena, Ilustracion, Interfaz, Panel, Presupuesto, Resalte, Tecla, Texto,
};

const VELOCIDAD_DEL_FONDO: f32 = 22.0;
const TAMANIO_DE_COBRE: f32 = 2.8;
const PUESTO_DE_COBRE: Vec3 = Vec3::new(-4.3, -0.7, 0.0);
const GIRO_DE_COBRE: f32 = PI * 0.86;
const VAIVEN_DE_LA_CAMARA: f32 = 0.9;
const APARTE_DE_LA_COSECHADORA: Vec3 = Vec3::new(70.0, -22.0, 0.0);
const EMPUJE_EN_EL_TITULO: f32 = 0.5;
const VELOCIDAD_DE_LA_CORRIENTE: f32 = 9.0;
const COLOR_DEL_TITULO: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_DEL_SUBTITULO: [f32; 4] = [0.35, 0.9, 0.82, 1.0];
const COLOR_DE_LAS_OPCIONES: [f32; 3] = [0.95, 0.92, 0.82];
const COLOR_DEL_RECORD: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const TITULO: &str = "ALA DE COBRE";
const SUBTITULO: &str = "COPPER WING";
const RENGLONES: [&str; 4] = ["JUGAR", "HANGAR", "OPCIONES", "SALIR"];
const TECLAS_ARRIBA: [Tecla; 2] = [Tecla::KeyW, Tecla::ArrowUp];
const TECLAS_ABAJO: [Tecla; 2] = [Tecla::KeyS, Tecla::ArrowDown];
const TECLAS_PARA_ACEPTAR: [Tecla; 2] = [Tecla::Enter, Tecla::Space];
const COLOR_ELEGIDO: [f32; 3] = [1.0, 0.82, 0.3];
const ALTURA_DEL_LOGO: f32 = 0.63;
const ANCHO_DEL_LOGO: f32 = 2.1;
const ALTURA_DEL_MENU: f32 = -0.41;
const SEPARACION_DEL_MENU: f32 = 0.095;
const ALTO_DEL_MENU: f32 = 0.055;
const PANEL_DEL_MENU: Panel = Panel {
    centro: Vec2::new(0.0, -0.555),
    medio_tamanio: Vec2::new(0.42, 0.205),
    resaltado: None,
};
const PANEL_CON_RECORD: Panel = Panel {
    centro: Vec2::new(0.0, -0.615),
    medio_tamanio: Vec2::new(0.42, 0.265),
    resaltado: None,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eleccion {
    Jugar,
    Hangar,
    Opciones,
    Salir,
}

pub struct Portada {
    tiempo: f32,
    silos: CampoDeSilos,
    cosechadora: Cosechadora,
    seleccion: usize,
}

impl Portada {
    pub fn nueva() -> Self {
        Self {
            tiempo: 0.0,
            silos: CampoDeSilos::nuevo(),
            cosechadora: Cosechadora::nueva(),
            seleccion: 0,
        }
    }

    pub fn aplicar_presupuesto(&mut self, presupuesto: Presupuesto) {
        self.silos.ajustar_densidad(presupuesto.densidad_de_silos);
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.tiempo += delta;
        self.silos.actualizar(VELOCIDAD_DEL_FONDO, delta);
    }

    pub fn elegir(&mut self, entrada: &Entrada) -> Option<Eleccion> {
        let pulsada = |teclas: &[Tecla]| teclas.iter().any(|tecla| entrada.fue_pulsada(*tecla));
        if entrada.fue_pulsada(Tecla::Escape) {
            return Some(Eleccion::Salir);
        }
        if pulsada(&TECLAS_ARRIBA) {
            self.seleccion = (self.seleccion + RENGLONES.len() - 1) % RENGLONES.len();
        }
        if pulsada(&TECLAS_ABAJO) {
            self.seleccion = (self.seleccion + 1) % RENGLONES.len();
        }
        if !pulsada(&TECLAS_PARA_ACEPTAR) {
            return None;
        }
        Some(match self.seleccion {
            0 => Eleccion::Jugar,
            1 => Eleccion::Hangar,
            2 => Eleccion::Opciones,
            _ => Eleccion::Salir,
        })
    }

    pub fn componer(
        &self,
        escena: &mut Escena,
        modelos: &Modelos,
        mejor_puntaje: u32,
        con_menu: bool,
    ) {
        let tiempo = self.tiempo;
        let balanceo = (tiempo * 0.3).sin();
        escena.ambiente = ambiente_de_verdeluz();
        escena.interfaz = Interfaz {
            oculta_indicadores: true,
            ..Interfaz::default()
        };
        escena.camara = Camara {
            posicion: Vec3::new(VAIVEN_DE_LA_CAMARA * balanceo, 1.2 + 0.2 * balanceo, 8.5),
            objetivo: Vec3::new(0.0, 1.5, -25.0),
            campo_visual: 55f32.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 1200.0,
            alabeo: 0.0,
        };
        let flotacion = Vec3::Y * (tiempo * 1.2).sin() * 0.2;
        let cobre = Mat4::from_translation(PUESTO_DE_COBRE + flotacion)
            * Mat4::from_rotation_z((tiempo * 0.7).sin() * 0.18)
            * Mat4::from_rotation_y(GIRO_DE_COBRE)
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_COBRE));
        modelos.laminas.poner_gigante_gaseoso(escena, Vec2::ZERO);
        escena.agregar(modelos.nave, cobre);
        let empuje = Empuje {
            intensidad: EMPUJE_EN_EL_TITULO,
            turbo: 0.0,
            fase: tiempo * VELOCIDAD_DE_LA_CORRIENTE,
            tiempo,
            muestras: muestras_para(1.0),
        };
        componer_tobera(escena, &Tobera::de_la_nave(cobre), &empuje);
        modelos.poner_la_cosechadora(
            escena,
            Mat4::from_translation(APARTE_DE_LA_COSECHADORA)
                * self.cosechadora.transformacion(Vec2::ZERO),
            Resalte::NEUTRO,
        );
        escena.agregar_varios(modelos.silo, self.silos.transformaciones());
        if con_menu {
            let logo = modelos.laminas.logo(ALTURA_DEL_LOGO, ANCHO_DEL_LOGO);
            self.escribir(escena, mejor_puntaje, logo);
        }
    }

    fn escribir(&self, escena: &mut Escena, mejor_puntaje: u32, logo: Option<Ilustracion>) {
        let pulso = 0.8 + 0.2 * (self.tiempo * 3.0).sin();
        let [rojo, verde, azul] = COLOR_DE_LAS_OPCIONES;
        let panel = if mejor_puntaje > 0 {
            PANEL_CON_RECORD
        } else {
            PANEL_DEL_MENU
        };
        escena.interfaz.panel = Some(panel);
        match logo {
            Some(logo) => escena.mostrar(logo),
            None => escena.escribir(Texto::centrado(
                TITULO,
                Vec2::new(0.0, 0.62),
                0.24,
                COLOR_DEL_TITULO,
            )),
        }
        escena.escribir(Texto::centrado(
            SUBTITULO,
            Vec2::new(0.0, 0.33),
            0.06,
            COLOR_DEL_SUBTITULO,
        ));
        for (numero, renglon) in RENGLONES.iter().enumerate() {
            let altura = ALTURA_DEL_MENU - numero as f32 * SEPARACION_DEL_MENU;
            let color = if numero == self.seleccion {
                escena.interfaz.resaltar_renglon(altura, ALTO_DEL_MENU);
                let [rojo, verde, azul] = COLOR_ELEGIDO;
                [rojo, verde, azul, pulso]
            } else {
                [rojo, verde, azul, 0.75]
            };
            escena.escribir(Texto::centrado(
                renglon,
                Vec2::new(0.0, altura),
                ALTO_DEL_MENU,
                color,
            ));
        }
        if mejor_puntaje > 0 {
            let record = format!("MEJOR PUNTAJE: {mejor_puntaje}");
            escena.escribir(Texto::centrado(
                &record,
                Vec2::new(0.0, -0.8),
                0.04,
                COLOR_DEL_RECORD,
            ));
        }
    }
}
