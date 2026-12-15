use glam::{Quat, Vec3};

use super::puestos::SUELO;
use super::taller::pieza;
use crate::juego::escenario::materiales::{HIERRO, HUESO, liso};
use crate::motor::{DatosModelo, Moldeador, Resplandor, Revestidor, Tinte};

const LUZ_DEL_FAROL: Tinte = Tinte::luminoso([70, 235, 210]);
pub const FAROL: Vec3 = Vec3::new(5.4, SUELO, -4.4);
const LAMPARA: Vec3 = Vec3::new(4.98, 0.52, -4.4);
const TAMANIO_DE_LA_LAMPARA: Vec3 = Vec3::new(0.2, 0.26, 0.2);
const LLAVE: Vec3 = Vec3::new(1.25, SUELO + 0.02, 2.75);
const COLOR_DEL_FAROL: [f32; 4] = [0.25, 0.92, 0.82, 0.0];
const RADIO_DEL_FAROL: f32 = 0.3;
const TAMANIO_DEL_NUCLEO: f32 = 0.3;

pub fn farol_y_llave(revestidor: &mut Revestidor) {
    pieza(
        revestidor,
        liso(HIERRO),
        FAROL + Vec3::Y * 1.1,
        Vec3::new(0.08, 2.2, 0.08),
        0.0,
    );
    pieza(
        revestidor,
        liso(HIERRO),
        FAROL + Vec3::Y * 0.025,
        Vec3::new(0.3, 0.05, 0.3),
        0.0,
    );
    let brazo = Vec3::new((FAROL.x + LAMPARA.x) * 0.5, 0.75, FAROL.z);
    pieza(
        revestidor,
        liso(HIERRO),
        brazo,
        Vec3::new(FAROL.x - LAMPARA.x + 0.06, 0.06, 0.06),
        0.0,
    );
    pieza(
        revestidor,
        liso(HIERRO),
        LAMPARA + Vec3::Y * 0.15,
        Vec3::new(0.28, 0.05, 0.28),
        0.0,
    );
    let giro = 0.6;
    pieza(
        revestidor,
        liso(HUESO),
        LLAVE,
        Vec3::new(0.45, 0.04, 0.08),
        giro,
    );
    let cabeza = LLAVE + Quat::from_rotation_y(giro) * Vec3::X * 0.24;
    pieza(
        revestidor,
        liso(HUESO),
        cabeza,
        Vec3::new(0.08, 0.04, 0.16),
        giro,
    );
}

pub fn moldear_lampara() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    moldeador.caja(
        LUZ_DEL_FAROL,
        LAMPARA,
        TAMANIO_DE_LA_LAMPARA,
        Quat::IDENTITY,
    );
    moldeador.terminar()
}

pub fn luz_del_farol(intensidad: f32) -> Resplandor {
    let nucleo = [0.8 * intensidad, intensidad, 0.96 * intensidad];
    Resplandor::redondo(LAMPARA, RADIO_DEL_FAROL, COLOR_DEL_FAROL)
        .con_nucleo(nucleo, TAMANIO_DEL_NUCLEO * intensidad.floor())
        .atenuado(intensidad)
}
