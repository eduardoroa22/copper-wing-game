use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Vec2, Vec3};

use super::arsenal::PUNTA_DEL_MORRO;
use super::carga::Carga;
use super::puntaje::premio_de_cosecha;
use super::simulacion::Simulacion;
use crate::motor::{Cinta, Escena, PuntoDeCinta, Resplandor, Texto};

const TEAL: [f32; 4] = [0.25, 1.35, 1.2, 0.35];
const NUCLEO: [f32; 3] = [0.85, 1.0, 0.95];
const AMBAR: [f32; 4] = [1.25, 0.78, 0.18, 0.0];
const LISTO: [f32; 4] = [0.35, 1.45, 1.25, 0.0];
const DORADO: [f32; 3] = [1.0, 0.66, 0.12];
const PARTICULAS: usize = 10;
const RADIO_DE_LAS_PARTICULAS: f32 = 3.4;
const GIRO_DEL_ROMBO: f32 = 2.6;

pub fn componer_la_carga(simulacion: &Simulacion, escena: &mut Escena) {
    let arsenal = &simulacion.arsenal;
    let carga = arsenal.carga();
    if let Some(progreso) = carga.progreso() {
        let nave = &simulacion.nave;
        let punta = nave.posicion().extend(0.0) + nave.morro().orientacion() * PUNTA_DEL_MORRO;
        componer_el_morro(escena, punta, progreso, carga.reloj());
        componer_el_rombo(escena, carga, punta, progreso);
    }
    for tiro in arsenal.tiros_cargados().tiros() {
        escena
            .agregar_resplandor(Resplandor::redondo(tiro.lugar, 1.4, TEAL).con_nucleo(NUCLEO, 0.4));
        let estela = -tiro.velocidad * 0.035;
        escena.agregar_resplandor(
            Resplandor::redondo(tiro.lugar + estela * 0.5, 0.7, TEAL)
                .alargado(estela)
                .atenuado(0.8),
        );
    }
    for rotulo in simulacion.efectos.rotulos_de_cosecha() {
        let opacidad = rotulo.opacidad();
        let alto = 0.05 + 0.03 * rotulo.crecida();
        let [rojo, verde, azul] = DORADO;
        let titulo = format!("+{} ¡COSECHA!", rotulo.cantidad);
        let premio = format!(
            "X{}  +{}",
            rotulo.cantidad,
            premio_de_cosecha(rotulo.cantidad)
        );
        escena.escribir(
            Texto::centrado(&titulo, Vec2::ZERO, alto, [rojo, verde, azul, opacidad])
                .sobre(rotulo.lugar),
        );
        escena.escribir(
            Texto::centrado(
                &premio,
                Vec2::new(0.0, -alto * 1.3),
                alto * 0.7,
                [1.0, 0.97, 0.88, opacidad],
            )
            .sobre(rotulo.lugar),
        );
    }
}

fn componer_el_morro(escena: &mut Escena, punta: Vec3, progreso: f32, reloj: f32) {
    let lleno = progreso >= 1.0;
    let latido = if lleno {
        1.0 + 0.12 * (reloj * TAU * 5.0).sin()
    } else {
        1.0
    };
    let radio = (0.25 + 0.8 * progreso) * latido;
    escena.agregar_resplandor(
        Resplandor::redondo(punta, radio, TEAL).con_nucleo(NUCLEO, 0.35 + 0.25 * progreso),
    );
    if lleno {
        return;
    }
    for numero in 0..PARTICULAS {
        let fase = (reloj * 2.4 + numero as f32 / PARTICULAS as f32).fract();
        let altura = 1.0 - 2.0 * (numero as f32 + 0.5) / PARTICULAS as f32;
        let angulo = numero as f32 * 2.4 + reloj * 1.5;
        let horizontal = (1.0 - altura * altura).sqrt();
        let rumbo = Vec3::new(angulo.cos() * horizontal, altura, angulo.sin() * horizontal);
        let lugar = punta + rumbo * RADIO_DE_LAS_PARTICULAS * (1.0 - fase);
        escena.agregar_resplandor(Resplandor::redondo(lugar, 0.16, TEAL).atenuado(fase));
    }
}

fn componer_el_rombo(escena: &mut Escena, carga: &Carga, punta: Vec3, progreso: f32) {
    let Some(blanco) = carga.fijado() else {
        return;
    };
    let distancia = blanco.centro.distance(punta);
    let color = if progreso >= 1.0 { LISTO } else { AMBAR };
    for (escala, sentido) in [(1.0, 1.0), (0.62, -1.6)] {
        let tamanio = (blanco.radio * 1.5 + distancia * 0.016) * escala;
        let giro = carga.reloj() * GIRO_DEL_ROMBO * sentido;
        let ancho = 0.05 + distancia * 0.0032 * escala;
        let puntos = (0..4)
            .map(|esquina| {
                let angulo = giro + esquina as f32 * FRAC_PI_2;
                PuntoDeCinta {
                    lugar: blanco.centro + (Vec2::from_angle(angulo) * tamanio).extend(0.0),
                    ancho,
                    color,
                }
            })
            .collect();
        escena.agregar_cinta(Cinta::cerrada(puntos));
    }
}
