use glam::{Mat4, Vec3};

use super::modelos::Modelos;
use super::radio::{MARCO_DEL_RETRATO, transmision};
use super::transmisiones::{Hablante, Semblante};
use crate::motor::{Actuacion, Camara, Escena, Movimiento, Retrato};

const GIRO_DE_RO: f32 = 0.0;
const GIRO_DE_BRUJULA: f32 = 0.0;
const ANIMACION_DE_RO: &str = "idle";
const VAIVEN_DE_RO: f32 = 0.12;
const VAIVEN_DE_BRUJULA: f32 = 0.25;
const FLOTACION_DE_BRUJULA: f32 = 0.03;

fn camara(posicion: Vec3, objetivo: Vec3, grados: f32) -> Camara {
    Camara {
        posicion,
        objetivo,
        campo_visual: grados.to_radians(),
        plano_cercano: 0.05,
        plano_lejano: 10.0,
        alabeo: 0.0,
    }
}

pub fn poner_retrato(escena: &mut Escena, semblante: &Semblante, modelos: &Modelos) {
    let pintado = modelos.laminas.retratos.ilustraciones(semblante);
    let con_lamina = pintado.is_some();
    match pintado {
        Some(ilustraciones) => ilustraciones
            .into_iter()
            .for_each(|ilustracion| escena.mostrar(ilustracion)),
        None => {
            let hablante = semblante.gesto.hablante();
            escena.retrato = Some(retrato_de(hablante, semblante.tiempo, modelos));
        }
    }
    let color = semblante.gesto.color();
    escena.interfaz.transmision = Some(transmision(color, semblante.tiempo, con_lamina));
}

fn retrato_de(hablante: Hablante, tiempo: f32, modelos: &Modelos) -> Retrato {
    match hablante {
        Hablante::Ro => Retrato {
            modelo: modelos.ro,
            transformacion: Mat4::from_rotation_y(GIRO_DE_RO + (tiempo * 0.8).sin() * VAIVEN_DE_RO),
            actuacion: Some(Actuacion::de(Movimiento {
                nombre: ANIMACION_DE_RO,
                instante: tiempo,
            })),
            camara: camara(Vec3::new(0.0, 0.36, 0.8), Vec3::new(0.0, 0.35, 0.0), 32.0),
            marco: MARCO_DEL_RETRATO,
        },
        Hablante::Mateo => Retrato {
            modelo: modelos.mateo,
            transformacion: Mat4::from_rotation_y((tiempo * 0.8).sin() * VAIVEN_DE_RO),
            actuacion: Some(Actuacion::de(Movimiento {
                nombre: ANIMACION_DE_RO,
                instante: tiempo,
            })),
            camara: camara(Vec3::new(0.0, 0.36, 0.8), Vec3::new(0.0, 0.35, 0.0), 32.0),
            marco: MARCO_DEL_RETRATO,
        },
        Hablante::Brujula => Retrato {
            modelo: modelos.brujula,
            transformacion: Mat4::from_translation(
                Vec3::Y * (tiempo * 2.0).sin() * FLOTACION_DE_BRUJULA,
            ) * Mat4::from_rotation_y(
                GIRO_DE_BRUJULA + (tiempo * 0.9).sin() * VAIVEN_DE_BRUJULA,
            ),
            actuacion: None,
            camara: camara(Vec3::new(0.0, 0.08, 1.7), Vec3::ZERO, 36.0),
            marco: MARCO_DEL_RETRATO,
        },
    }
}
