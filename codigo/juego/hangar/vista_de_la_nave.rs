use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Vec3};

use super::aeronave::Aeronave;
use super::ficha::{Giro, Helice};
use crate::juego::modelos::Modelos;
use crate::motor::{Actuacion, Escena, Movimiento, Resalte};

const GESTO_AL_VOLAR: &str = "conducir";
const TAMANIO_DE_BRUJULA: f32 = 0.11;
const VUELTAS_POR_SEGUNDO: f32 = 4.6;

pub struct Figura {
    pub aeronave: Aeronave,
    pub forma: Mat4,
    pub tiempo: f32,
    pub resalte: Resalte,
    pub retroceso: f32,
}

pub fn componer_la_aeronave(figura: &Figura, modelos: &Modelos, escena: &mut Escena) {
    let ficha = figura.aeronave.ficha();
    let aeronaves = &modelos.aeronaves;
    escena.agregar_resaltado(
        aeronaves.casco(figura.aeronave),
        figura.forma,
        figura.resalte,
    );
    for helice in ficha.helices {
        escena.agregar_resaltado(
            modelos.helice,
            figura.forma * forma_de_la_helice(helice, figura.tiempo),
            figura.resalte,
        );
    }
    if let Some(montura) = ficha.montura {
        let culata = Vec3::NEG_Z * 0.03 * figura.retroceso;
        escena.agregar_varios_resaltados(
            aeronaves.pieza(montura.pieza),
            montura.lugares.iter().map(|lugar| {
                figura.forma
                    * Mat4::from_translation(*lugar + culata)
                    * Mat4::from_scale(Vec3::splat(montura.tamanio))
            }),
            figura.resalte,
        );
    }
    if let Some(asiento) = ficha.asiento {
        let piloto = figura.forma
            * Mat4::from_translation(asiento.lugar)
            * Mat4::from_scale(Vec3::splat(asiento.tamanio));
        let gesto = Movimiento {
            nombre: GESTO_AL_VOLAR,
            instante: figura.tiempo,
        };
        escena.agregar_animado(modelos.ro, piloto, Actuacion::de(gesto));
    }
    if let Some(puesto) = ficha.puesto_de_brujula {
        let brujula = figura.forma
            * Mat4::from_translation(puesto)
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_BRUJULA));
        escena.agregar_resaltado(modelos.brujula, brujula, figura.resalte);
    }
}

fn forma_de_la_helice(helice: &Helice, tiempo: f32) -> Mat4 {
    let vuelta = tiempo * VUELTAS_POR_SEGUNDO * std::f32::consts::TAU;
    let postura = match helice.giro {
        Giro::DeFrente => Mat4::IDENTITY,
        Giro::Tumbado => Mat4::from_rotation_x(-FRAC_PI_2),
    };
    Mat4::from_translation(helice.lugar)
        * postura
        * Mat4::from_rotation_z(vuelta)
        * Mat4::from_scale(Vec3::splat(helice.diametro))
}
