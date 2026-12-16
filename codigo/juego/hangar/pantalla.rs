use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::aeronave::Aeronave;
use super::vista_de_la_nave::{Figura, componer_la_aeronave};
use crate::juego::ambiente::ambiente_de_verdeluz;
use crate::juego::armas::{Equipo, componer_el_armamento};
use crate::juego::modelos::Modelos;
use crate::juego::propulsor::{Empuje, Tobera, componer_tobera, muestras_para};
use crate::juego::resaltes::RESALTE_ALIADO;
use crate::motor::{
    Alineacion, Camara, Entrada, Escena, Interfaz, Panel, Tecla, Texto, guardar_numero, leer_numero,
};

const ARCHIVO: &str = "aeronave.txt";
const TECLAS_IZQUIERDA: [Tecla; 2] = [Tecla::KeyA, Tecla::ArrowLeft];
const TECLAS_DERECHA: [Tecla; 2] = [Tecla::KeyD, Tecla::ArrowRight];
const TECLAS_PARA_ACEPTAR: [Tecla; 2] = [Tecla::Enter, Tecla::Space];
const VUELTA: f32 = 0.42;
const ENTRADA: f32 = 0.35;
const LARGO_EN_PANTALLA: f32 = 4.1;
const CENTRO: Vec3 = Vec3::new(-2.1, 0.35, 0.0);
const COBRE: [f32; 4] = [0.95, 0.6, 0.3, 1.0];
const DORADO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const HUESO: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const TEAL: [f32; 4] = [0.45, 0.85, 0.8, 1.0];
const APAGADO: [f32; 4] = [0.68, 0.74, 0.74, 0.85];
const COLUMNA: f32 = 0.45;
const PANEL: Panel = Panel {
    centro: Vec2::new(0.98, 0.0),
    medio_tamanio: Vec2::new(0.6, 0.58),
    resaltado: None,
};
const CASCO_DE_REFERENCIA: f32 = 9.0;
const AGILIDAD_DE_REFERENCIA: f32 = 1.3;
const CASILLAS: usize = 10;

pub fn hangar_de_depuracion() -> Option<Hangar> {
    let clave = std::env::var("COPPER_WING_NAVE").ok()?.parse().ok()?;
    Aeronave::desde_clave(clave).map(Hangar::con)
}

pub fn empieza_en_el_hangar() -> bool {
    std::env::var_os("COPPER_WING_HANGAR").is_some()
}

pub struct Hangar {
    elegida: Aeronave,
    equipo: Equipo,
    tiempo: f32,
    desde_el_cambio: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Salida {
    Elegir(Aeronave),
    Volver,
}

impl Hangar {
    pub fn cargar() -> Self {
        Self::con(
            leer_numero(ARCHIVO)
                .and_then(Aeronave::desde_clave)
                .unwrap_or_default(),
        )
    }

    pub fn con(elegida: Aeronave) -> Self {
        Self {
            elegida,
            equipo: Equipo::de(elegida),
            tiempo: 0.0,
            desde_el_cambio: ENTRADA,
        }
    }

    pub fn elegida(&self) -> Aeronave {
        self.elegida
    }

    pub fn actualizar(&mut self, entrada: &Entrada, delta: f32) -> Option<Salida> {
        self.tiempo += delta;
        self.desde_el_cambio += delta;
        let pulsada = |teclas: &[Tecla]| teclas.iter().any(|tecla| entrada.fue_pulsada(*tecla));
        if pulsada(&TECLAS_IZQUIERDA) {
            self.cambiar(-1);
        }
        if pulsada(&TECLAS_DERECHA) {
            self.cambiar(1);
        }
        if pulsada(&TECLAS_PARA_ACEPTAR) {
            return Some(Salida::Elegir(self.elegida));
        }
        entrada.fue_pulsada(Tecla::Escape).then_some(Salida::Volver)
    }

    pub fn guardar(&self) -> bool {
        guardar_numero(ARCHIVO, self.elegida as u32).is_ok()
    }

    pub fn componer(&self, escena: &mut Escena, modelos: &Modelos) {
        escena.ambiente = ambiente_de_verdeluz();
        escena.interfaz = Interfaz {
            oculta_indicadores: true,
            panel: Some(PANEL),
            ..Interfaz::default()
        };
        escena.camara = Camara {
            posicion: Vec3::new(0.0, 1.7, 8.6),
            objetivo: Vec3::new(0.0, 0.2, 0.0),
            campo_visual: 46f32.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 1200.0,
            alabeo: 0.0,
        };
        modelos.laminas.poner_gigante_gaseoso(escena, Vec2::ZERO);
        let forma = self.forma();
        let figura = Figura {
            aeronave: self.elegida,
            forma,
            tiempo: self.tiempo,
            resalte: RESALTE_ALIADO,
            retroceso: 0.0,
        };
        componer_la_aeronave(&figura, modelos, escena);
        componer_el_armamento(&self.equipo, forma, modelos, escena);
        let empuje = Empuje {
            intensidad: 0.35,
            turbo: 0.0,
            fase: self.tiempo * 9.0,
            tiempo: self.tiempo,
            muestras: muestras_para(1.0),
        };
        for motor in self.elegida.ficha().planta.motores {
            componer_tobera(escena, &Tobera::del_motor(forma, motor), &empuje);
        }
        self.escribir(escena);
    }

    fn cambiar(&mut self, paso: isize) {
        self.elegida = self.elegida.a_un_paso(paso);
        self.equipo = Equipo::de(self.elegida);
        self.desde_el_cambio = 0.0;
    }

    fn forma(&self) -> Mat4 {
        let llegada = (self.desde_el_cambio / ENTRADA).clamp(0.0, 1.0);
        let suave = llegada * llegada * (3.0 - 2.0 * llegada);
        let flotacion = Vec3::Y * (self.tiempo * 1.3).sin() * 0.08;
        Mat4::from_translation(CENTRO + flotacion)
            * Mat4::from_rotation_x(0.16)
            * Mat4::from_rotation_y(PI * 0.2 + self.tiempo * VUELTA + (1.0 - suave) * 1.4)
            * Mat4::from_scale(Vec3::splat(LARGO_EN_PANTALLA * (0.6 + 0.4 * suave)))
    }

    fn escribir(&self, escena: &mut Escena) {
        let ficha = self.elegida.ficha();
        escena.escribir(Texto::centrado("HANGAR", Vec2::new(0.0, 0.84), 0.1, COBRE));
        let mut renglones = vec![
            (ficha.nombre.to_string(), 0.085, DORADO),
            (ficha.oficio.to_string(), 0.048, TEAL),
            (
                format!("NIVEL {}", ficha.nivel.max(1)),
                0.048,
                if ficha.nivel == 0 { APAGADO } else { HUESO },
            ),
            (
                format!(
                    "CASCO     {}",
                    barra(ficha.casco as f32 / CASCO_DE_REFERENCIA)
                ),
                0.048,
                HUESO,
            ),
            (
                format!(
                    "AGILIDAD  {}",
                    barra(ficha.agilidad / AGILIDAD_DE_REFERENCIA)
                ),
                0.048,
                HUESO,
            ),
            (ficha.canion.nombre().to_string(), 0.048, HUESO),
        ];
        for lanzadera in ficha.lanzaderas {
            renglones.push((
                format!("{} X{}", lanzadera.misil.nombre(), lanzadera.puestos.len()),
                0.048,
                HUESO,
            ));
        }
        if ficha.drones > 0 {
            renglones.push((format!("DRONES X{}", ficha.drones), 0.048, HUESO));
        }
        let mut altura = 0.47;
        for (contenido, alto, color) in renglones {
            escena.escribir(
                Texto::centrado(&contenido, Vec2::new(COLUMNA, altura), alto, color)
                    .alineado(Alineacion::Izquierda, 1.1)
                    .anclado(Vec2::ZERO),
            );
            altura -= alto * 1.2 + 0.055;
        }
        escena.escribir(Texto::centrado(
            "A / D: CAMBIAR · ENTER: VOLAR CON ELLA · ESC: VOLVER",
            Vec2::new(0.0, -0.84),
            0.05,
            APAGADO,
        ));
    }
}

fn barra(fraccion: f32) -> String {
    let llenas = (fraccion.clamp(0.0, 1.0) * CASILLAS as f32).round() as usize;
    "I".repeat(llenas) + &".".repeat(CASILLAS - llenas)
}
