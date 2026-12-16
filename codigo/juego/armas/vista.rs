use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Mat4, Quat, Vec2, Vec3};

use super::equipo::Equipo;
use super::misiles::{Humareda, Misil, VIDA_DEL_RASTRO};
use super::rayo::{ALCANCE_DEL_RAYO, Trayecto};
use super::tipos::TipoDeMisil;
use crate::juego::modelos::Modelos;
use crate::juego::resaltes::RESALTE_ALIADO;
use crate::motor::{Alineacion, Cinta, Escena, PuntoDeCinta, Resplandor, Texto};

const LLAMA: [f32; 4] = [1.3, 0.55, 0.14, 0.0];
const NUCLEO_DE_LA_LLAMA: [f32; 3] = [1.0, 0.95, 0.8];
const HUMO: [f32; 3] = [0.74, 0.7, 0.66];
const MARCA: [f32; 4] = [1.25, 0.6, 0.12, 0.0];
const RAYO: [f32; 3] = [0.2, 0.75, 1.0];
const BLANCO: [f32; 3] = [0.9, 1.0, 1.0];
const AMBAR: [f32; 4] = [1.2, 0.75, 0.2, 0.0];
const HUESO: [f32; 4] = [0.95, 0.92, 0.82, 1.0];
const DORADO: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const APAGADO: [f32; 4] = [0.6, 0.66, 0.66, 0.9];
const ESQUINA: Vec2 = Vec2::new(-1.0, -1.0);
const COLUMNA_DEL_TABLERO: f32 = 0.05;
const PRIMER_RENGLON: f32 = 0.49;
const SEPARACION: f32 = 0.075;
const ALTO_DE_LETRA: f32 = 0.05;
const GOTAS_DEL_RAYO: usize = 14;

pub fn componer_el_armamento(equipo: &Equipo, nave: Mat4, modelos: &Modelos, escena: &mut Escena) {
    let aeronaves = &modelos.aeronaves;
    for (tipo, puesto, crecida) in equipo.lanzamisiles.montados() {
        let forma = nave
            * Mat4::from_translation(puesto)
            * Mat4::from_scale(Vec3::splat(tipo.montado() * crecida.max(0.05)));
        escena.agregar_resaltado(aeronaves.misil(tipo), forma, RESALTE_ALIADO);
    }
    for misil in equipo.misiles.en_vuelo() {
        componer_el_misil(misil, modelos, escena);
    }
    for (tipo, rastro) in equipo.misiles.rastros() {
        if rastro.len() > 1 {
            escena.agregar_cinta(estela(tipo, rastro));
        }
    }
    for dron in equipo.drones.fuera() {
        escena.agregar_resaltado(aeronaves.dron, dron.forma(), RESALTE_ALIADO);
        escena.agregar_resplandor(Resplandor::redondo(dron.lugar, 0.9, AMBAR).atenuado(0.16));
    }
    escena.agregar_resplandores(equipo.drones.tiros().trazos().map(|(centro, semieje)| {
        Resplandor::redondo(centro, 0.5, AMBAR)
            .alargado(semieje)
            .con_nucleo(NUCLEO_DE_LA_LLAMA, 0.3)
    }));
    for blanco in equipo.lanzamisiles.fijados() {
        escena.agregar_cinta(marca_de_calor(blanco.centro, blanco.radio));
    }
    if let Some((trayecto, fuerza, tiempo)) = equipo.rayo.visible() {
        componer_el_rayo(trayecto, fuerza, tiempo, escena);
    }
}

pub fn escribir_el_armamento(equipo: &Equipo, escena: &mut Escena) {
    let mut renglones = Vec::new();
    for (tipo, listos, puestos) in equipo.lanzamisiles.existencias() {
        let lleno = listos == puestos;
        let color = if lleno { HUESO } else { APAGADO };
        renglones.push((format!("V  {} {listos}/{puestos}", tipo.nombre()), color));
    }
    let drones = &equipo.drones;
    if drones.cuantos() > 0 {
        renglones.push(if !drones.fuera().is_empty() {
            let segundos = drones.tiempo_restante().ceil();
            (format!("G  DRONES FUERA {segundos:.0} S"), DORADO)
        } else if drones.recarga() > 0.0 {
            (
                format!("G  DRONES EN {:.0} S", drones.recarga().ceil()),
                APAGADO,
            )
        } else {
            (format!("G  DRONES {}", drones.cuantos()), HUESO)
        });
    }
    for (numero, (contenido, color)) in renglones.iter().rev().enumerate() {
        let lugar = Vec2::new(
            COLUMNA_DEL_TABLERO,
            PRIMER_RENGLON + numero as f32 * SEPARACION,
        );
        escena.escribir(
            Texto::centrado(contenido, lugar, ALTO_DE_LETRA, *color)
                .anclado(ESQUINA)
                .alineado(Alineacion::Izquierda, 0.9),
        );
    }
}

fn componer_el_misil(misil: &Misil, modelos: &Modelos, escena: &mut Escena) {
    let vuelo = misil.tipo.vuelo();
    let giro = Quat::from_rotation_arc(Vec3::Z, misil.rumbo)
        * Quat::from_rotation_z(misil.edad * PI * 0.8);
    let forma =
        Mat4::from_scale_rotation_translation(Vec3::splat(vuelo.tamanio), giro, misil.lugar);
    escena.agregar_resaltado(modelos.aeronaves.misil(misil.tipo), forma, RESALTE_ALIADO);
    if !misil.encendido() {
        return;
    }
    let cola = misil.lugar - misil.rumbo * vuelo.tamanio * 0.5;
    let latido = 1.0 + 0.2 * (misil.edad * 52.0).sin();
    let largo = vuelo.llama * 1.7 * latido;
    escena.agregar_resplandor(
        Resplandor::redondo(cola - misil.rumbo * largo * 0.6, vuelo.llama * 0.62, LLAMA)
            .alargado(misil.rumbo * largo)
            .con_nucleo(NUCLEO_DE_LA_LLAMA, 0.42),
    );
    escena.agregar_resplandor(
        Resplandor::redondo(cola, vuelo.llama * 1.2, LLAMA).atenuado(0.25 * latido),
    );
}

fn estela(tipo: TipoDeMisil, rastro: &[Humareda]) -> Cinta {
    let llama = tipo.vuelo().llama;
    let ultimo = (rastro.len() - 1) as f32;
    let puntos = rastro
        .iter()
        .enumerate()
        .map(|(numero, humareda)| {
            let edad = (humareda.edad / VIDA_DEL_RASTRO).clamp(0.0, 1.0);
            let cola = (numero as f32 / ultimo * 4.0).min(1.0);
            let cobertura = 0.5 * (1.0 - edad).powf(1.3) * cola;
            let calor = (1.0 - edad * 5.0).max(0.0) * 0.7;
            PuntoDeCinta {
                lugar: humareda.lugar,
                ancho: llama * (0.34 + 1.15 * edad),
                color: [
                    (HUMO[0] + calor) * cobertura,
                    (HUMO[1] + calor * 0.4) * cobertura,
                    HUMO[2] * cobertura,
                    cobertura,
                ],
            }
        })
        .collect();
    Cinta::abierta(puntos)
}

fn marca_de_calor(centro: Vec3, radio: f32) -> Cinta {
    let distancia = centro.length();
    let tamanio = radio * 1.35 + distancia * 0.012;
    let puntos = (0..4)
        .map(|esquina| PuntoDeCinta {
            lugar: centro
                + (Vec2::from_angle(esquina as f32 * FRAC_PI_2 + FRAC_PI_2 * 0.5) * tamanio)
                    .extend(0.0),
            ancho: 0.04 + distancia * 0.0024,
            color: MARCA,
        })
        .collect();
    Cinta::cerrada(puntos)
}

fn componer_el_rayo(trayecto: Trayecto, fuerza: f32, tiempo: f32, escena: &mut Escena) {
    let recta = |ancho: f32, color: [f32; 3], brillo: f32| {
        let puntos = (0..=10)
            .map(|paso| {
                let avance = paso as f32 / 10.0;
                let apagado = brillo * fuerza * (1.0 - 0.75 * avance);
                PuntoDeCinta {
                    lugar: trayecto.origen + trayecto.rumbo * ALCANCE_DEL_RAYO * avance,
                    ancho: ancho * (1.0 + 1.6 * avance),
                    color: [
                        color[0] * apagado,
                        color[1] * apagado,
                        color[2] * apagado,
                        0.1 * apagado,
                    ],
                }
            })
            .collect();
        Cinta::abierta(puntos)
    };
    let latido = 1.0 + 0.1 * (tiempo * 38.0).sin();
    escena.agregar_cinta(recta(1.7 * latido, RAYO, 0.42));
    escena.agregar_cinta(recta(0.75, RAYO, 0.9));
    escena.agregar_cinta(recta(0.3, BLANCO, 1.1));
    let [rojo, verde, azul] = RAYO;
    escena.agregar_resplandor(
        Resplandor::redondo(trayecto.origen, 1.5 * latido, [rojo, verde, azul, 0.0])
            .con_nucleo(BLANCO, 0.35)
            .atenuado(fuerza),
    );
    let lado = trayecto.rumbo.cross(Vec3::Y).normalize_or(Vec3::X);
    let alto = lado.cross(trayecto.rumbo);
    for gota in 0..GOTAS_DEL_RAYO {
        let fase = (tiempo * 1.9 + gota as f32 / GOTAS_DEL_RAYO as f32).fract();
        let angulo = gota as f32 * 2.4 + tiempo * 9.0 + fase * TAU;
        let vuelta = (lado * angulo.cos() + alto * angulo.sin()) * (0.6 + 1.3 * fase);
        let lugar = trayecto.origen + trayecto.rumbo * (4.0 + fase * 90.0) + vuelta;
        escena.agregar_resplandor(
            Resplandor::redondo(lugar, 0.28, [rojo, verde, azul, 0.0])
                .alargado(trayecto.rumbo * 0.9)
                .atenuado((1.0 - fase) * fuerza),
        );
    }
}
