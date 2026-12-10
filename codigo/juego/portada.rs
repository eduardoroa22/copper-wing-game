use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::ambiente::ambiente_de_verdeluz;
use super::campo_de_silos::CampoDeSilos;
use super::cosechadora::Cosechadora;
use super::modelos::Modelos;
use crate::motor::{Camara, Escena, Interfaz, Texto};

const VELOCIDAD_DEL_FONDO: f32 = 22.0;
const TAMANIO_DE_COBRE: f32 = 2.8;
const COLOR_DEL_TITULO: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const COLOR_DEL_SUBTITULO: [f32; 4] = [0.35, 0.9, 0.82, 1.0];
const COLOR_DE_LAS_OPCIONES: [f32; 3] = [0.95, 0.92, 0.82];
const COLOR_DEL_RECORD: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const TITULO: &str = "ALA DE COBRE";
const SUBTITULO: &str = "COPPER WING";
const JUGAR: &str = "ENTER: JUGAR";
const SALIR: &str = "ESC: SALIR";

pub struct Portada {
    tiempo: f32,
    silos: CampoDeSilos,
    cosechadora: Cosechadora,
}

impl Portada {
    pub fn nueva() -> Self {
        Self {
            tiempo: 0.0,
            silos: CampoDeSilos::nuevo(),
            cosechadora: Cosechadora::nueva(),
        }
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.tiempo += delta;
        self.silos.actualizar(VELOCIDAD_DEL_FONDO, delta);
    }

    pub fn componer(&self, escena: &mut Escena, modelos: &Modelos, mejor_puntaje: u32) {
        let tiempo = self.tiempo;
        let balanceo = (tiempo * 0.3).sin();
        escena.ambiente = ambiente_de_verdeluz();
        escena.interfaz = Interfaz {
            oculta_indicadores: true,
            ..Interfaz::default()
        };
        escena.camara = Camara {
            posicion: Vec3::new(4.5 * balanceo, 1.2 + 0.4 * balanceo, 8.5),
            objetivo: Vec3::new(0.0, 1.5, -25.0),
            campo_visual: 55f32.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 1200.0,
        };
        let cobre = Mat4::from_translation(Vec3::new(0.0, -0.8 + (tiempo * 1.2).sin() * 0.25, 0.0))
            * Mat4::from_rotation_z((tiempo * 0.7).sin() * 0.18)
            * Mat4::from_rotation_y(PI)
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_COBRE));
        escena.agregar(modelos.nave, cobre);
        escena.agregar(
            modelos.cosechadora,
            self.cosechadora.transformacion(Vec2::ZERO),
        );
        escena.agregar_varios(modelos.silo, self.silos.transformaciones());
        self.escribir(escena, mejor_puntaje);
    }

    fn escribir(&self, escena: &mut Escena, mejor_puntaje: u32) {
        let pulso = 0.6 + 0.4 * (self.tiempo * 3.0).sin();
        let [rojo, verde, azul] = COLOR_DE_LAS_OPCIONES;
        escena.escribir(Texto::centrado(
            TITULO,
            Vec2::new(0.0, 0.62),
            0.24,
            COLOR_DEL_TITULO,
        ));
        escena.escribir(Texto::centrado(
            SUBTITULO,
            Vec2::new(0.0, 0.33),
            0.06,
            COLOR_DEL_SUBTITULO,
        ));
        escena.escribir(Texto::centrado(
            JUGAR,
            Vec2::new(0.0, -0.55),
            0.06,
            [rojo, verde, azul, pulso],
        ));
        escena.escribir(Texto::centrado(
            SALIR,
            Vec2::new(0.0, -0.67),
            0.04,
            [rojo, verde, azul, 0.8],
        ));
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
