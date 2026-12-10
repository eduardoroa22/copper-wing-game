use glam::{Quat, Vec3};

use super::paleta::{ACERO, ACERO_CLARO, LUZ_ROJA, LUZ_TOXICA, PELIGRO};
use crate::motor::{DatosModelo, Moldeador};

const LADOS_DEL_FUSELAJE: usize = 6;
const FUSELAJE: [(f32, f32, f32); 5] = [
    (4.1, 0.55, 0.1),
    (3.3, 1.05, 0.05),
    (1.4, 1.0, 0.1),
    (-1.6, 0.75, 0.25),
    (-4.3, 0.3, 0.55),
];
const ENVERGADURA: f32 = 11.0;
const BOQUILLAS: usize = 5;

pub fn fumigador() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    fuselaje(&mut moldeador);
    alas(&mut moldeador);
    cola(&mut moldeador);
    tolva(&mut moldeador);
    moldeador.terminar()
}

fn aro(x: f32, radio: f32, altura: f32) -> Vec<Vec3> {
    (0..LADOS_DEL_FUSELAJE)
        .map(|lado| {
            let angulo = (lado as f32 + 0.5) / LADOS_DEL_FUSELAJE as f32 * std::f32::consts::TAU;
            Vec3::new(x, altura + angulo.cos() * radio, angulo.sin() * radio)
        })
        .collect()
}

fn fuselaje(moldeador: &mut Moldeador) {
    let aros: Vec<Vec<Vec3>> = FUSELAJE
        .iter()
        .map(|(x, radio, altura)| aro(*x, *radio, *altura))
        .collect();
    for (indice, par) in aros.windows(2).enumerate() {
        let tinte = if indice == 1 { PELIGRO } else { ACERO };
        let interior = Vec3::new((par[0][0].x + par[1][0].x) * 0.5, 0.2, 0.0);
        moldeador.franja(tinte, &par[1], &par[0], interior);
    }
    if let (Some(nariz), Some(popa)) = (aros.first(), aros.last()) {
        moldeador.piramide(ACERO_CLARO, nariz, Vec3::new(4.7, 0.1, 0.0));
        moldeador.poligono(ACERO, popa, Vec3::new(-3.0, 0.5, 0.0));
    }
    moldeador.caja(
        ACERO_CLARO,
        Vec3::new(4.75, 0.1, 0.0),
        Vec3::new(0.15, 3.4, 0.4),
        Quat::from_rotation_x(0.5),
    );
    moldeador.caja(
        LUZ_ROJA,
        Vec3::new(2.6, 1.05, 0.0),
        Vec3::new(0.9, 0.35, 0.9),
        Quat::IDENTITY,
    );
}

fn alas(moldeador: &mut Moldeador) {
    moldeador.caja(
        PELIGRO,
        Vec3::new(1.2, -0.55, 0.0),
        Vec3::new(2.2, 0.28, ENVERGADURA),
        Quat::IDENTITY,
    );
    for lado in [-1.0, 1.0] {
        moldeador.caja(
            ACERO,
            Vec3::new(1.2, -0.5, lado * (ENVERGADURA * 0.5 - 0.6)),
            Vec3::new(2.3, 0.34, 1.2),
            Quat::IDENTITY,
        );
    }
    let barra = Vec3::new(0.1, -0.95, 0.0);
    moldeador.caja(
        ACERO_CLARO,
        barra,
        Vec3::new(0.22, 0.22, ENVERGADURA * 0.85),
        Quat::IDENTITY,
    );
    for boquilla in 0..BOQUILLAS {
        let z = (boquilla as f32 / (BOQUILLAS - 1) as f32 - 0.5) * ENVERGADURA * 0.8;
        moldeador.caja(
            LUZ_TOXICA,
            barra + Vec3::new(0.0, -0.2, z),
            Vec3::splat(0.38),
            Quat::IDENTITY,
        );
    }
}

fn cola(moldeador: &mut Moldeador) {
    let seccion = |z: f32| {
        [
            Vec3::new(-4.4, 0.6, z),
            Vec3::new(-2.8, 0.7, z),
            Vec3::new(-4.3, 2.6, z),
        ]
    };
    moldeador.prisma(PELIGRO, &seccion(-0.12), &seccion(0.12));
    moldeador.caja(
        ACERO,
        Vec3::new(-3.8, 0.6, 0.0),
        Vec3::new(1.2, 0.2, 4.2),
        Quat::IDENTITY,
    );
}

fn tolva(moldeador: &mut Moldeador) {
    moldeador.caja(
        LUZ_TOXICA,
        Vec3::new(0.3, 1.35, 0.0),
        Vec3::new(2.2, 1.1, 1.4),
        Quat::IDENTITY,
    );
    for x in [-0.6, 1.2] {
        moldeador.caja(
            ACERO,
            Vec3::new(x, 1.35, 0.0),
            Vec3::new(0.25, 1.25, 1.55),
            Quat::IDENTITY,
        );
    }
}
