use std::f32::consts::TAU;

use glam::{Quat, Vec3};

use crate::motor::{Moldeador, Tinte};

pub const ACERO: Tinte = Tinte::mate([64, 68, 76]);
pub const ACERO_OSCURO: Tinte = Tinte::mate([36, 38, 44]);
pub const COSTILLA: Tinte = Tinte::mate([100, 106, 118]);
pub const ACERO_CLARO: Tinte = Tinte::mate([170, 176, 188]);
pub const ACERO_MEDIO: Tinte = Tinte::mate([116, 122, 134]);
pub const JUNTA: Tinte = Tinte::mate([20, 21, 25]);
pub const FRANJA_NARANJA: Tinte = Tinte::mate([255, 196, 70]);
pub const FRANJA_NEGRA: Tinte = Tinte::mate([24, 28, 34]);
pub const CARCASA: Tinte = Tinte::mate([46, 48, 54]);
pub const TUBERIA: Tinte = Tinte::mate([86, 84, 86]);
pub const LAMPARA: Tinte = Tinte::luminoso([255, 46, 28]);
pub const FILO: Tinte = Tinte::luminoso([255, 150, 40]);
pub const PUNTA: Tinte = Tinte::luminoso([255, 112, 26]);

pub fn franjas_de_peligro(
    moldeador: &mut Moldeador,
    esquina: Vec3,
    ancho: Vec3,
    largo: Vec3,
    cantidad: usize,
) {
    let frente = ancho.cross(largo).normalize_or(Vec3::Z) * 0.01;
    let interior = esquina + ancho * 0.5 + largo * 0.5 - frente * 10.0;
    let fondo = [
        esquina,
        esquina + ancho,
        esquina + ancho + largo,
        esquina + largo,
    ];
    moldeador.poligono(FRANJA_NEGRA, &fondo, interior);
    let paso = 1.0 / (cantidad as f32 * 2.0 + 1.0);
    for indice in 0..cantidad {
        let inicio = paso * (indice as f32 * 2.0 + 0.5);
        let a = esquina + largo * inicio + frente;
        let franja = [
            a,
            a + largo * paso,
            a + ancho + largo * paso * 2.0,
            a + ancho + largo * paso,
        ];
        moldeador.poligono(FRANJA_NARANJA, &franja, interior);
    }
}

pub fn cilindro(
    moldeador: &mut Moldeador,
    tinte: Tinte,
    radio: f32,
    desde: f32,
    hasta: f32,
    giro: Quat,
    centro: Vec3,
) {
    const LADOS: usize = 8;
    let aro = |altura: f32| -> [Vec3; LADOS] {
        std::array::from_fn(|lado| {
            let angulo = lado as f32 / LADOS as f32 * TAU;
            centro + giro * Vec3::new(altura, angulo.cos() * radio, angulo.sin() * radio)
        })
    };
    moldeador.prisma(tinte, &aro(desde), &aro(hasta));
}
