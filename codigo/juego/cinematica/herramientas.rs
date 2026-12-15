use glam::{Quat, Vec3};

use crate::juego::escenario::materiales::{Chapa, HUESO, LATON, liso, veta};
use crate::motor::Revestidor;

const CARAS_DE_LA_LATA: usize = 8;

pub fn herramientas_del_banco(revestidor: &mut Revestidor, tablero: Vec3) {
    martillo(revestidor, tablero + Vec3::new(-0.05, 0.03, 0.26), 0.5);
    aceitera(revestidor, tablero + Vec3::new(1.0, 0.0, -0.2));
    plano(revestidor, tablero + Vec3::new(-0.12, 0.006, -0.15), -0.15);
    tornillos(revestidor, tablero + Vec3::new(0.95, 0.02, 0.22));
}

fn martillo(revestidor: &mut Revestidor, centro: Vec3, angulo: f32) {
    let giro = Quat::from_rotation_y(angulo);
    revestidor.caja(veta(1), centro, Vec3::new(0.38, 0.035, 0.04), giro);
    revestidor.caja(
        liso(Chapa::Acero.placa(1)),
        centro + giro * Vec3::new(0.18, 0.015, 0.0),
        Vec3::new(0.07, 0.07, 0.17),
        giro,
    );
}

fn aceitera(revestidor: &mut Revestidor, pie: Vec3) {
    let hombro = pie + Vec3::Y * 0.16;
    revestidor.tubo(LATON, pie, hombro, 0.075, CARAS_DE_LA_LATA);
    revestidor.caja(
        liso(LATON),
        hombro,
        Vec3::new(0.12, 0.02, 0.12),
        Quat::IDENTITY,
    );
    revestidor.tubo(
        liso(LATON),
        hombro,
        hombro + Vec3::new(0.1, 0.14, 0.0),
        0.014,
        4,
    );
}

fn plano(revestidor: &mut Revestidor, centro: Vec3, angulo: f32) {
    let giro = Quat::from_rotation_y(angulo);
    revestidor.caja(liso(HUESO), centro, Vec3::new(0.46, 0.008, 0.32), giro);
    let canto = giro * Vec3::X * 0.25;
    let largo = giro * Vec3::Z * 0.17;
    revestidor.tubo(
        liso(HUESO),
        centro + canto - largo + Vec3::Y * 0.02,
        centro + canto + largo + Vec3::Y * 0.02,
        0.025,
        6,
    );
}

fn tornillos(revestidor: &mut Revestidor, centro: Vec3) {
    for (x, z, angulo) in [
        (0.0, 0.0, 0.2),
        (0.09, 0.05, 1.1),
        (-0.07, 0.06, 2.0),
        (0.03, -0.08, 0.7),
    ] {
        revestidor.caja(
            liso(Chapa::Acero.placa(0)),
            centro + Vec3::new(x, 0.0, z),
            Vec3::new(0.07, 0.025, 0.025),
            Quat::from_rotation_y(angulo),
        );
    }
}
