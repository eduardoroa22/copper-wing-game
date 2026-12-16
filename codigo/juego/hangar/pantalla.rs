use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::aeronave::Aeronave;
use super::granero::{Compra, Granero};
use super::rotulos::{PANEL, escribir_el_hangar};
use super::vista_de_la_nave::{Figura, componer_la_aeronave};
use crate::juego::ambiente::ambiente_de_verdeluz;
use crate::juego::armas::{Equipo, componer_el_armamento};
use crate::juego::modelos::Modelos;
use crate::juego::propulsor::{Empuje, Tobera, componer_tobera, muestras_para};
use crate::juego::resaltes::{RESALTE_ALIADO, RESALTE_DE_SEMILLA};
use crate::motor::{Camara, Entrada, Escena, Interfaz, Tecla, guardar_numero, leer_numero};

const ARCHIVO: &str = "aeronave.txt";
const TECLAS_IZQUIERDA: [Tecla; 2] = [Tecla::KeyA, Tecla::ArrowLeft];
const TECLAS_DERECHA: [Tecla; 2] = [Tecla::KeyD, Tecla::ArrowRight];
const TECLAS_PARA_ACEPTAR: [Tecla; 2] = [Tecla::Enter, Tecla::Space];
const VUELTA: f32 = 0.42;
const ENTRADA: f32 = 0.35;
const LARGO_EN_PANTALLA: f32 = 4.1;
const CENTRO: Vec3 = Vec3::new(-2.1, 0.35, 0.0);
const DURACION_DEL_AVISO: f32 = 2.4;
const LUGAR_DE_LA_SEMILLA: Vec3 = Vec3::new(3.12, 2.64, 0.6);
const TAMANIO_DE_LA_SEMILLA: f32 = 0.42;
const SOMBRA_DE_LO_AJENO: [f32; 3] = [0.03, 0.05, 0.07];
const FUERZA_DE_LA_SOMBRA: f32 = 0.62;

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
    aviso: Option<(String, f32)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Salida {
    Elegir(Aeronave),
    Comprada,
    Volver,
}

impl Hangar {
    pub fn cargar(granero: &Granero) -> Self {
        Self::con(
            leer_numero(ARCHIVO)
                .and_then(Aeronave::desde_clave)
                .filter(|aeronave| granero.tiene(*aeronave))
                .unwrap_or_default(),
        )
    }

    pub fn con(elegida: Aeronave) -> Self {
        Self {
            elegida,
            equipo: Equipo::de(elegida),
            tiempo: 0.0,
            desde_el_cambio: ENTRADA,
            aviso: None,
        }
    }

    pub fn elegida(&self) -> Aeronave {
        self.elegida
    }

    pub fn actualizar(
        &mut self,
        entrada: &Entrada,
        granero: &mut Granero,
        delta: f32,
    ) -> Option<Salida> {
        self.tiempo += delta;
        self.desde_el_cambio += delta;
        if let Some((_, restante)) = &mut self.aviso {
            *restante -= delta;
        }
        self.aviso = self.aviso.take().filter(|(_, restante)| *restante > 0.0);
        let pulsada = |teclas: &[Tecla]| teclas.iter().any(|tecla| entrada.fue_pulsada(*tecla));
        if pulsada(&TECLAS_IZQUIERDA) {
            self.cambiar(-1);
        }
        if pulsada(&TECLAS_DERECHA) {
            self.cambiar(1);
        }
        if pulsada(&TECLAS_PARA_ACEPTAR) {
            return match granero.comprar(self.elegida) {
                Compra::YaEraTuya => Some(Salida::Elegir(self.elegida)),
                Compra::Hecha => {
                    let nombre = self.elegida.ficha().nombre;
                    self.avisar(format!("¡{nombre} YA ES TUYA!"));
                    Some(Salida::Comprada)
                }
                Compra::Faltan(semillas) => {
                    self.avisar(format!("TE FALTAN {semillas} SEMILLAS"));
                    None
                }
            };
        }
        entrada.fue_pulsada(Tecla::Escape).then_some(Salida::Volver)
    }

    pub fn guardar(&self) -> bool {
        guardar_numero(ARCHIVO, self.elegida as u32).is_ok()
    }

    pub fn componer(&self, escena: &mut Escena, modelos: &Modelos, granero: &Granero) {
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
            resalte: if granero.tiene(self.elegida) {
                RESALTE_ALIADO
            } else {
                RESALTE_ALIADO.con_destello(SOMBRA_DE_LO_AJENO, FUERZA_DE_LA_SOMBRA)
            },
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
        let semilla = Mat4::from_translation(LUGAR_DE_LA_SEMILLA)
            * Mat4::from_rotation_y(self.tiempo * 1.4)
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_LA_SEMILLA));
        escena.agregar_resaltado(modelos.semilla_dorada, semilla, RESALTE_DE_SEMILLA);
        let aviso = self.aviso.as_ref().map(|(texto, _)| texto.as_str());
        escribir_el_hangar(escena, self.elegida, granero, aviso);
    }

    fn avisar(&mut self, texto: String) {
        self.aviso = Some((texto, DURACION_DEL_AVISO));
    }

    fn cambiar(&mut self, paso: isize) {
        self.aviso = None;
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
}
