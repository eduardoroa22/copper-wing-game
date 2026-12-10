use glam::{Quat, Vec3};

use super::adornos::{circulo, columna};
use super::paleta::{ACERO, ACERO_CLARO, LUZ_ROJA, MADERA, PELIGRO, TRAPO};
use crate::motor::{DatosModelo, Moldeador};

pub const ALTURA_DE_LA_CABEZA: f32 = 7.2;
pub const RADIO_DE_LA_CABEZA: f32 = 2.3;
pub const ALTURA_DE_LA_BALIZA: f32 = 3.9;
const ALTO_DE_LA_CABEZA: f32 = 3.0;
const ALTURA_DE_LOS_BRAZOS: f32 = -2.6;
const LARGO_DE_LOS_BRAZOS: f32 = 9.4;
const TIRAS_DE_TRAPO: [(f32, f32, f32); 4] = [
    (-3.9, 2.2, 0.18),
    (-2.8, 1.5, -0.12),
    (2.9, 1.8, 0.1),
    (4.0, 2.5, -0.2),
];

pub fn espantapajaros() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    pedestal(&mut moldeador);
    brazos(&mut moldeador);
    cabeza(&mut moldeador);
    moldeador.terminar()
}

fn pedestal(moldeador: &mut Moldeador) {
    let suelo = Vec3::NEG_Y * ALTURA_DE_LA_CABEZA;
    let abajo = circulo(suelo, 1.7, 6);
    let arriba = circulo(suelo + Vec3::Y * 0.9, 1.1, 6);
    moldeador.prisma(ACERO, &abajo, &arriba);
    columna(moldeador, PELIGRO, suelo + Vec3::Y * 0.9, 1.15, 0.35);
    let mastil = suelo + Vec3::Y * 1.2;
    let alto = ALTURA_DE_LA_CABEZA - 1.2 - ALTO_DE_LA_CABEZA * 0.5;
    columna(moldeador, MADERA, mastil, 0.34, alto + 0.2);
}

fn brazos(moldeador: &mut Moldeador) {
    let travesanio = Vec3::Y * ALTURA_DE_LOS_BRAZOS;
    moldeador.caja(
        MADERA,
        travesanio,
        Vec3::new(LARGO_DE_LOS_BRAZOS, 0.42, 0.42),
        Quat::IDENTITY,
    );
    for (x, largo, giro) in TIRAS_DE_TRAPO {
        let centro = travesanio + Vec3::new(x, -largo * 0.5, 0.0);
        moldeador.caja(
            TRAPO,
            centro,
            Vec3::new(0.9, largo, 0.14),
            Quat::from_rotation_z(giro),
        );
    }
}

fn cabeza(moldeador: &mut Moldeador) {
    let medio = ALTO_DE_LA_CABEZA * 0.5;
    let abajo = circulo(Vec3::NEG_Y * medio, RADIO_DE_LA_CABEZA * 0.8, 6);
    let cintura = circulo(Vec3::NEG_Y * medio * 0.3, RADIO_DE_LA_CABEZA, 6);
    let arriba = circulo(Vec3::Y * medio, RADIO_DE_LA_CABEZA * 0.9, 6);
    moldeador.franja(ACERO, &abajo, &cintura, Vec3::ZERO);
    moldeador.franja(ACERO, &cintura, &arriba, Vec3::ZERO);
    moldeador.poligono(ACERO, &abajo, Vec3::ZERO);
    let cupula = Vec3::Y * (medio + 1.2);
    moldeador.piramide(ACERO_CLARO, &arriba, cupula);
    let franja_naranja = circulo(Vec3::NEG_Y * medio * 0.75, RADIO_DE_LA_CABEZA * 0.89, 6);
    let franja_alta = circulo(Vec3::NEG_Y * medio * 0.35, RADIO_DE_LA_CABEZA * 1.02, 6);
    moldeador.franja(
        PELIGRO,
        &franja_naranja,
        &franja_alta,
        Vec3::NEG_Y * medio * 0.5,
    );
    let frente = RADIO_DE_LA_CABEZA * 0.87;
    moldeador.caja(
        LUZ_ROJA,
        Vec3::new(0.0, 0.25, frente + 0.05),
        Vec3::new(1.9, 0.55, 0.22),
        Quat::IDENTITY,
    );
    for lado in [-0.7, 0.7] {
        moldeador.caja(
            ACERO_CLARO,
            Vec3::new(lado, -0.45, frente + 1.4),
            Vec3::new(0.5, 0.5, 3.0),
            Quat::IDENTITY,
        );
    }
    columna(moldeador, ACERO, cupula - Vec3::Y * 0.3, 0.22, 1.2);
    moldeador.caja(
        LUZ_ROJA,
        Vec3::Y * ALTURA_DE_LA_BALIZA,
        Vec3::splat(1.25),
        Quat::from_rotation_y(0.78),
    );
}

#[cfg(test)]
mod pruebas {
    use super::{ALTURA_DE_LA_CABEZA, espantapajaros};

    #[test]
    fn el_espantapajaros_se_apoya_en_el_suelo_y_su_cabeza_queda_en_el_origen() {
        let modelo = espantapajaros();
        let pieza = &modelo.piezas[0];
        let alturas = pieza.vertices.iter().map(|vertice| vertice.posicion[1]);
        let mas_bajo = alturas.clone().fold(f32::MAX, f32::min);
        let mas_alto = alturas.fold(f32::MIN, f32::max);
        assert!((mas_bajo + ALTURA_DE_LA_CABEZA).abs() < 0.01);
        assert!(mas_alto > 3.5 && mas_alto < 5.0);
        assert!(pieza.vertices.len() / 3 < 500);
    }
}
