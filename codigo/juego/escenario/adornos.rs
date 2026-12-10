use glam::{Quat, Vec3};

use super::paleta::{
    ACERO, COBRE, COBRE_OSCURO, HOJA, HOJA_CLARA, HUESO, LUZ_TEAL, TEAL_PINTADO, TRONCO,
};
use crate::motor::{Moldeador, Tinte, contorno};

pub fn circulo(centro: Vec3, radio: f32, lados: usize) -> Vec<Vec3> {
    contorno(centro, std::iter::repeat_n((radio, radio), lados))
}

pub fn columna(moldeador: &mut Moldeador, tinte: Tinte, base: Vec3, radio: f32, alto: f32) {
    let abajo = circulo(base, radio, 6);
    let arriba = circulo(base + Vec3::Y * alto, radio, 6);
    moldeador.prisma(tinte, &abajo, &arriba);
}

pub fn copa(moldeador: &mut Moldeador, tinte: Tinte, centro: Vec3, radio: f32, alto: f32) {
    let lados = if radio < 1.5 { 5 } else { 6 };
    let cintura = circulo(centro, radio, lados);
    moldeador.abanico(tinte, &cintura, centro + Vec3::Y * alto * 0.65, centro);
    moldeador.abanico(tinte, &cintura, centro - Vec3::Y * alto * 0.35, centro);
}

pub fn arbol(moldeador: &mut Moldeador, base: Vec3, alto: f32) {
    columna(moldeador, TRONCO, base, alto * 0.08, alto * 0.45);
    copa(
        moldeador,
        HOJA,
        base + Vec3::Y * alto * 0.55,
        alto * 0.32,
        alto * 0.7,
    );
    let arriba = base + Vec3::new(alto * 0.06, alto * 0.86, -alto * 0.04);
    copa(moldeador, HOJA_CLARA, arriba, alto * 0.2, alto * 0.42);
}

pub fn cobertizo(moldeador: &mut Moldeador, suelo: Vec3, ancho: f32, fondo: f32) {
    let alto = ancho * 0.55;
    let centro = suelo + Vec3::Y * alto * 0.5;
    moldeador.caja(HUESO, centro, Vec3::new(ancho, alto, fondo), Quat::IDENTITY);
    let puerta = suelo + Vec3::new(0.0, alto * 0.35, fondo * 0.5 + 0.05);
    moldeador.caja(
        COBRE_OSCURO,
        puerta,
        Vec3::new(ancho * 0.35, alto * 0.7, 0.2),
        Quat::IDENTITY,
    );
    let alero = ancho * 0.6;
    let cumbre = alto * 0.55;
    let mitad = fondo * 0.5 + 0.4;
    let seccion = |z: f32| {
        [
            suelo + Vec3::new(-alero, alto, z),
            suelo + Vec3::new(alero, alto, z),
            suelo + Vec3::new(0.0, alto + cumbre, z),
        ]
    };
    moldeador.prisma(COBRE, &seccion(-mitad), &seccion(mitad));
}

pub fn tanque(moldeador: &mut Moldeador, suelo: Vec3, radio: f32) {
    let alto = radio * 2.2;
    columna(moldeador, ACERO, suelo, radio * 0.25, alto * 0.45);
    let cuerpo = suelo + Vec3::Y * alto * 0.45;
    columna(moldeador, TEAL_PINTADO, cuerpo, radio, alto * 0.5);
    columna(
        moldeador,
        COBRE,
        cuerpo + Vec3::Y * alto * 0.2,
        radio * 1.06,
        alto * 0.08,
    );
    let tapa = circulo(cuerpo + Vec3::Y * alto * 0.5, radio, 6);
    moldeador.piramide(COBRE, &tapa, cuerpo + Vec3::Y * alto * 0.7);
}

pub fn farol_de_riego(moldeador: &mut Moldeador, suelo: Vec3, alto: f32) {
    columna(moldeador, COBRE_OSCURO, suelo, 0.18, alto);
    moldeador.caja(
        LUZ_TEAL,
        suelo + Vec3::Y * (alto + 0.3),
        Vec3::splat(0.75),
        Quat::from_rotation_y(0.78),
    );
}
