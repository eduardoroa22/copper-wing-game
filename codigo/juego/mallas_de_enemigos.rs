use std::f32::consts::TAU;

use glam::{EulerRot, Quat, Vec3};

use crate::motor::{DatosModelo, Moldeador, Tinte};

const ACERO: Tinte = Tinte::mate([92, 98, 110]);
const ACERO_OSCURO: Tinte = Tinte::mate([40, 42, 48]);
const OXIDO: Tinte = Tinte::mate([128, 66, 36]);
const NARANJA: Tinte = Tinte::mate([255, 150, 50]);
const BRASA: Tinte = Tinte::luminoso([255, 70, 28]);
const ANILLOS_DE_ESPINAS: [(f32, usize); 5] = [(1.0, 1), (0.6, 5), (0.0, 7), (-0.6, 5), (-1.0, 1)];
const RADIO_DE_LA_MINA: f32 = 1.45;
const LARGO_DE_LA_ESPINA: f32 = 1.5;

pub fn escudo_de_empacadora() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    for (x, giro, hondura) in [(-0.3, 0.42, -0.06), (0.0, 0.0, 0.0), (0.3, -0.42, -0.06)] {
        let rotacion = Quat::from_rotation_y(-giro);
        let centro = Vec3::new(x, 0.0, hondura);
        moldeador.caja(ACERO, centro, Vec3::new(0.31, 0.74, 0.05), rotacion);
        for alto in [-0.33, 0.33] {
            moldeador.caja(
                ACERO_OSCURO,
                centro + Vec3::new(0.0, alto, 0.02),
                Vec3::new(0.32, 0.07, 0.07),
                rotacion,
            );
        }
        for franja in -1..=1 {
            moldeador.caja(
                NARANJA,
                centro + rotacion * Vec3::new(0.0, franja as f32 * 0.17, 0.03),
                Vec3::new(0.27, 0.05, 0.012),
                rotacion * Quat::from_rotation_z(0.5),
            );
        }
    }
    moldeador.terminar()
}

pub fn mina_de_espinas() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let giros = [
        (Quat::IDENTITY, OXIDO),
        (
            Quat::from_euler(EulerRot::XYZ, 0.78, 0.0, 0.78),
            ACERO_OSCURO,
        ),
        (Quat::from_euler(EulerRot::XYZ, 0.0, 0.78, 0.61), OXIDO),
    ];
    for (giro, tinte) in giros {
        let lado = Vec3::splat(RADIO_DE_LA_MINA * 1.25);
        moldeador.caja(tinte, Vec3::ZERO, lado, giro);
    }
    for (altura, cantidad) in ANILLOS_DE_ESPINAS {
        let ancho = (1.0 - altura * altura).max(0.0).sqrt();
        for espina in 0..cantidad {
            let angulo = espina as f32 / cantidad as f32 * TAU + altura;
            let rumbo = Vec3::new(angulo.cos() * ancho, altura, angulo.sin() * ancho);
            espina_hacia(&mut moldeador, rumbo);
        }
    }
    moldeador.caja(
        BRASA,
        Vec3::ZERO,
        Vec3::new(RADIO_DE_LA_MINA * 2.0, 0.22, 0.22),
        Quat::IDENTITY,
    );
    moldeador.terminar()
}

fn espina_hacia(moldeador: &mut Moldeador, rumbo: Vec3) {
    let rumbo = rumbo.normalize_or(Vec3::Y);
    let giro = Quat::from_rotation_arc(Vec3::Y, rumbo);
    let base = rumbo * (RADIO_DE_LA_MINA * 0.75);
    let punta = rumbo * (RADIO_DE_LA_MINA + LARGO_DE_LA_ESPINA);
    let pie = [
        Vec3::new(0.26, 0.0, 0.0),
        Vec3::new(-0.13, 0.0, 0.23),
        Vec3::new(-0.13, 0.0, -0.23),
    ]
    .map(|esquina| base + giro * esquina);
    let interior = base.lerp(punta, 0.3);
    for lado in 0..3 {
        moldeador.triangulo(ACERO, [pie[lado], pie[(lado + 1) % 3], punta], interior);
    }
}
