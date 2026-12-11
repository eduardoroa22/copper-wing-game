use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};

use super::paleta_del_interior::{
    ACERO, ACERO_OSCURO, CARCASA, COSTILLA, FILO, JUNTA, LAMPARA, TUBERIA, cilindro,
    franjas_de_peligro,
};
use crate::motor::{DatosModelo, Moldeador};

pub const LAMPARAS_DEL_PANEL: [Vec3; 2] = [Vec3::new(-0.04, 1.18, 0.0), Vec3::new(0.3, 1.18, 0.0)];

pub fn panel_liso() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    panel_base(&mut moldeador);
    moldeador.terminar()
}

pub fn panel_con_franja() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    panel_base(&mut moldeador);
    moldeador.terminar()
}

pub fn panel_con_lamparas() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    panel_base(&mut moldeador);
    banda_de_peligro(&mut moldeador);
    for lampara in LAMPARAS_DEL_PANEL {
        let base = Vec3::new(lampara.x, 0.8, 0.0);
        moldeador.caja(CARCASA, base, Vec3::new(0.07, 0.6, 0.1), Quat::IDENTITY);
        moldeador.caja(
            LAMPARA,
            lampara - Vec3::Y * 0.06,
            Vec3::new(0.05, 0.14, 0.07),
            Quat::IDENTITY,
        );
    }
    moldeador.terminar()
}

pub fn panel_con_tuberia() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    panel_base(&mut moldeador);
    for (lado, alto) in [(0.18, 0.9), (0.32, 0.95)] {
        let centro = Vec3::new(lado, alto, 0.0);
        tubo_aplastado(&mut moldeador, centro);
        for z in [-0.3, 0.3] {
            moldeador.caja(
                CARCASA,
                Vec3::new(lado, 0.7, z),
                Vec3::new(0.05, 0.4, 0.04),
                Quat::IDENTITY,
            );
        }
    }
    moldeador.terminar()
}

pub fn maquinaria() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    moldeador.caja(
        ACERO_OSCURO,
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(7.0, 2.0, 6.0),
        Quat::IDENTITY,
    );
    franjas_de_peligro(
        &mut moldeador,
        Vec3::new(-3.5, 1.0, 3.01),
        Vec3::X * 7.0,
        Vec3::Y * 0.9,
        5,
    );
    let rueda = Quat::from_rotation_z(FRAC_PI_2);
    cilindro(
        &mut moldeador,
        COSTILLA,
        2.8,
        2.0,
        2.8,
        rueda,
        Vec3::new(-1.0, 0.0, 0.0),
    );
    for diente in 0..10 {
        let angulo = diente as f32 / 10.0 * TAU;
        let lugar = Vec3::new(-1.0 + angulo.cos() * 3.1, 2.4, angulo.sin() * 3.1);
        let giro = Quat::from_rotation_y(-angulo);
        moldeador.caja(COSTILLA, lugar, Vec3::new(1.0, 0.8, 0.8), giro);
    }
    cilindro(
        &mut moldeador,
        FILO,
        0.8,
        2.6,
        3.2,
        rueda,
        Vec3::new(-1.0, 0.0, 0.0),
    );
    moldeador.caja(
        CARCASA,
        Vec3::new(2.6, 2.6, 0.0),
        Vec3::new(1.4, 1.6, 4.0),
        Quat::IDENTITY,
    );
    cilindro(
        &mut moldeador,
        TUBERIA,
        0.45,
        -6.0,
        6.0,
        Quat::from_rotation_y(FRAC_PI_2),
        Vec3::new(2.6, 3.0, 0.0),
    );
    moldeador.caja(
        LAMPARA,
        Vec3::new(2.6, 3.5, 2.1),
        Vec3::new(0.5, 0.5, 0.3),
        Quat::IDENTITY,
    );
    moldeador.terminar()
}

fn banda_de_peligro(moldeador: &mut Moldeador) {
    franjas_de_peligro(
        moldeador,
        Vec3::new(-0.27, 0.53, -0.4),
        Vec3::NEG_X * 0.2,
        Vec3::Z * 0.8,
        6,
    );
}

fn panel_base(moldeador: &mut Moldeador) {
    moldeador.caja(ACERO, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY);
    for lado in [-1.0, 1.0] {
        moldeador.caja(
            COSTILLA,
            Vec3::new(0.0, 0.68, lado * 0.44),
            Vec3::new(1.0, 0.36, 0.07),
            Quat::IDENTITY,
        );
        moldeador.caja(
            JUNTA,
            Vec3::new(lado * 0.25, 0.52, 0.0),
            Vec3::new(0.012, 0.04, 0.86),
            Quat::IDENTITY,
        );
    }
    moldeador.caja(
        JUNTA,
        Vec3::new(0.0, 0.52, 0.0),
        Vec3::new(1.0, 0.04, 0.015),
        Quat::IDENTITY,
    );
}

fn tubo_aplastado(moldeador: &mut Moldeador, centro: Vec3) {
    const LADOS: usize = 8;
    let aro = |z: f32| -> [Vec3; LADOS] {
        std::array::from_fn(|lado| {
            let angulo = lado as f32 / LADOS as f32 * TAU;
            centro + Vec3::new(angulo.cos() * 0.03, angulo.sin() * 0.3, z)
        })
    };
    moldeador.prisma(TUBERIA, &aro(-0.5), &aro(0.5));
}
