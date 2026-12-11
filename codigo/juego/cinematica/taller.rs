use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Quat, Vec3};

use super::puestos::SUELO;
use crate::juego::escenario::forma_de_la_terraza;
use crate::juego::modelos::Modelos;
use crate::motor::{Almacen, DatosModelo, Escena, IdModelo, Moldeador, Resplandor, Tinte};

const TABLA_CLARA: Tinte = Tinte::mate([122, 84, 52]);
const TABLA_OSCURA: Tinte = Tinte::mate([106, 72, 44]);
const MARCO: Tinte = Tinte::mate([62, 40, 26]);
const CERCA: Tinte = Tinte::mate([120, 88, 58]);
const MADERA: Tinte = Tinte::mate([150, 108, 64]);
const FLEJE: Tinte = Tinte::mate([98, 68, 40]);
const OXIDO: Tinte = Tinte::mate([140, 41, 26]);
const ACERO: Tinte = Tinte::mate([140, 145, 153]);
const HIERRO: Tinte = Tinte::mate([52, 50, 48]);
const LUZ_DEL_FAROL: Tinte = Tinte::luminoso([70, 235, 210]);
const TABLAS: usize = 12;
const LARGO_DE_LA_PLATAFORMA: f32 = 14.0;
const FONDO_DE_LA_PLATAFORMA: f32 = 12.0;
const CENTRO_DE_LA_PLATAFORMA: Vec3 = Vec3::new(0.0, SUELO - 0.15, 1.0);
const JUNTA: f32 = 0.04;
const CIMA_DE_LA_TERRAZA: Vec3 = Vec3::new(0.0, -2.4, 1.0);
const ESTIRAMIENTO_DE_LA_TERRAZA: f32 = 0.5;
const ALTO_DE_LOS_PILOTES: f32 = 0.9;
const ANCHO_DE_LA_TERRAZA: f32 = 24.0;
const TAMANIO_DEL_BIDON: f32 = 0.9;
const BIDONES: [(Vec3, f32, bool); 3] = [
    (Vec3::new(-2.8, SUELO, -2.2), 0.3, false),
    (Vec3::new(-2.0, SUELO, -2.6), 1.2, false),
    (Vec3::new(-3.6, SUELO, -3.0), 0.4, true),
];
pub const CAJAS: [(Vec3, f32, f32); 3] = [
    (Vec3::new(3.6, SUELO, -1.8), 0.8, 0.0),
    (Vec3::new(3.55, SUELO + 0.8, -1.75), 0.6, 0.3),
    (Vec3::new(4.45, SUELO, -1.2), 0.5, -0.2),
];
const BANCO: Vec3 = Vec3::new(-3.2, SUELO, 1.8);
pub const FAROL: Vec3 = Vec3::new(4.2, SUELO, 2.4);
const LAMPARA: Vec3 = Vec3::new(3.78, 0.52, 2.4);
const LLAVE: Vec3 = Vec3::new(1.25, SUELO + 0.02, 2.75);
const ANILLOS: [(Vec3, f32); 2] = [
    (Vec3::new(-60.0, 10.0, -140.0), 0.35),
    (Vec3::new(70.0, -5.0, -220.0), -0.5),
];
const TAMANIO_DE_LOS_ANILLOS: f32 = 0.5;
const GIRO_DE_LOS_ANILLOS: f32 = 0.1;
const COLOR_DEL_FAROL: [f32; 4] = [0.25, 0.92, 0.82, 0.0];
const RADIO_DEL_FAROL: f32 = 0.6;

fn pieza(moldeador: &mut Moldeador, tinte: Tinte, centro: Vec3, tamanio: Vec3, giro: f32) {
    moldeador.caja(tinte, centro, tamanio, Quat::from_rotation_y(giro));
}

fn plataforma(moldeador: &mut Moldeador) {
    let ancho = (FONDO_DE_LA_PLATAFORMA - JUNTA * (TABLAS - 1) as f32) / TABLAS as f32;
    let fondo = CENTRO_DE_LA_PLATAFORMA.z - FONDO_DE_LA_PLATAFORMA * 0.5;
    for tabla in 0..TABLAS {
        let tinte = [TABLA_CLARA, TABLA_OSCURA][tabla % 2];
        let z = fondo + ancho * 0.5 + tabla as f32 * (ancho + JUNTA);
        let centro = Vec3::new(CENTRO_DE_LA_PLATAFORMA.x, CENTRO_DE_LA_PLATAFORMA.y, z);
        let largo = LARGO_DE_LA_PLATAFORMA - 0.15 * (tabla % 3) as f32;
        pieza(moldeador, tinte, centro, Vec3::new(largo, 0.3, ancho), 0.0);
    }
    let medio = Vec3::new(LARGO_DE_LA_PLATAFORMA, 0.0, FONDO_DE_LA_PLATAFORMA) * 0.5;
    let largo_de_viga = Vec3::new(0.3, 0.4, FONDO_DE_LA_PLATAFORMA + 0.3);
    let largo_de_travesanio = Vec3::new(LARGO_DE_LA_PLATAFORMA, 0.4, 0.3);
    for lado in [-1.0, 1.0] {
        let viga = CENTRO_DE_LA_PLATAFORMA + Vec3::new(medio.x * lado, -0.12, 0.0);
        pieza(moldeador, MARCO, viga, largo_de_viga, 0.0);
        let travesanio = CENTRO_DE_LA_PLATAFORMA + Vec3::new(0.0, -0.12, medio.z * lado);
        pieza(moldeador, MARCO, travesanio, largo_de_travesanio, 0.0);
    }
    let pilote = Vec3::new(0.22, ALTO_DE_LOS_PILOTES, 0.22);
    for x in [-1.0, -0.33, 0.33, 1.0] {
        for z in [-1.0, 0.0, 1.0] {
            let lugar = Vec3::new(medio.x * x, -ALTO_DE_LOS_PILOTES * 0.5, medio.z * z);
            pieza(
                moldeador,
                MARCO,
                CENTRO_DE_LA_PLATAFORMA + lugar,
                pilote,
                0.0,
            );
        }
    }
}

fn cerca(moldeador: &mut Moldeador) {
    let atras = -4.85;
    for poste in 0..9 {
        let x = -6.8 + poste as f32 * 1.7;
        pieza(
            moldeador,
            CERCA,
            Vec3::new(x, SUELO + 0.55, atras),
            Vec3::new(0.12, 1.1, 0.12),
            0.0,
        );
    }
    for poste in 1..4 {
        let z = atras + poste as f32 * 1.4;
        pieza(
            moldeador,
            CERCA,
            Vec3::new(-6.8, SUELO + 0.55, z),
            Vec3::new(0.12, 1.1, 0.12),
            0.0,
        );
    }
    for altura in [0.4, 0.78] {
        let y = SUELO + altura;
        pieza(
            moldeador,
            CERCA,
            Vec3::new(0.0, y, atras),
            Vec3::new(13.8, 0.09, 0.05),
            0.0,
        );
        pieza(
            moldeador,
            CERCA,
            Vec3::new(-6.8, y, atras + 2.1),
            Vec3::new(0.05, 0.09, 4.2),
            0.0,
        );
    }
}

fn banco(moldeador: &mut Moldeador) {
    pieza(
        moldeador,
        MADERA,
        BANCO + Vec3::Y * 0.89,
        Vec3::new(2.4, 0.12, 0.9),
        0.0,
    );
    pieza(
        moldeador,
        FLEJE,
        BANCO + Vec3::Y * 0.3,
        Vec3::new(2.2, 0.05, 0.8),
        0.0,
    );
    for (x, z) in [(-1.1, -0.35), (1.1, -0.35), (-1.1, 0.35), (1.1, 0.35)] {
        pieza(
            moldeador,
            FLEJE,
            BANCO + Vec3::new(x, 0.42, z),
            Vec3::new(0.1, 0.84, 0.1),
            0.0,
        );
    }
    let tablero = BANCO.y + 0.95;
    for (x, z, giro) in [(-0.65, -0.05, 0.1), (0.5, 0.1, -0.25)] {
        let caja = Vec3::new(BANCO.x + x, tablero + 0.175, BANCO.z + z);
        pieza(moldeador, OXIDO, caja, Vec3::new(0.6, 0.35, 0.35), giro);
        pieza(
            moldeador,
            ACERO,
            caja + Vec3::Y * 0.2,
            Vec3::new(0.3, 0.04, 0.04),
            giro,
        );
    }
}

fn cajas(moldeador: &mut Moldeador) {
    for (base, lado, giro) in CAJAS {
        let centro = base + Vec3::Y * lado * 0.5;
        pieza(moldeador, MADERA, centro, Vec3::splat(lado), giro);
        let fleje = Vec3::new(lado * 1.03, lado * 0.14, lado * 1.03);
        pieza(moldeador, FLEJE, centro, fleje, giro);
    }
}

fn farol_y_llave(moldeador: &mut Moldeador) {
    pieza(
        moldeador,
        HIERRO,
        FAROL + Vec3::Y * 1.1,
        Vec3::new(0.08, 2.2, 0.08),
        0.0,
    );
    pieza(
        moldeador,
        HIERRO,
        FAROL + Vec3::Y * 0.025,
        Vec3::new(0.3, 0.05, 0.3),
        0.0,
    );
    let brazo = Vec3::new((FAROL.x + LAMPARA.x) * 0.5, 0.75, FAROL.z);
    pieza(
        moldeador,
        HIERRO,
        brazo,
        Vec3::new(FAROL.x - LAMPARA.x + 0.06, 0.06, 0.06),
        0.0,
    );
    pieza(
        moldeador,
        HIERRO,
        LAMPARA + Vec3::Y * 0.15,
        Vec3::new(0.28, 0.05, 0.28),
        0.0,
    );
    pieza(
        moldeador,
        LUZ_DEL_FAROL,
        LAMPARA,
        Vec3::new(0.2, 0.26, 0.2),
        0.0,
    );
    let giro = 0.6;
    pieza(moldeador, ACERO, LLAVE, Vec3::new(0.45, 0.04, 0.08), giro);
    let cabeza = LLAVE + Quat::from_rotation_y(giro) * Vec3::X * 0.24;
    pieza(moldeador, ACERO, cabeza, Vec3::new(0.08, 0.04, 0.16), giro);
}

fn moldear_taller() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    plataforma(&mut moldeador);
    cerca(&mut moldeador);
    banco(&mut moldeador);
    cajas(&mut moldeador);
    farol_y_llave(&mut moldeador);
    moldeador.terminar()
}

fn forma_del_bidon(lugar: Vec3, giro: f32, tumbado: bool) -> Mat4 {
    let tumbo = if tumbado { FRAC_PI_2 } else { 0.0 };
    let alto = if tumbado { 0.968 } else { 1.0 } * TAMANIO_DEL_BIDON * 0.5;
    Mat4::from_translation(lugar + Vec3::Y * alto)
        * Mat4::from_rotation_y(giro)
        * Mat4::from_rotation_z(tumbo)
        * Mat4::from_scale(Vec3::splat(TAMANIO_DEL_BIDON))
}

pub fn bidones() -> impl Iterator<Item = (Vec3, f32, bool)> {
    BIDONES.into_iter()
}

pub struct Taller {
    malla: IdModelo,
}

impl Taller {
    pub fn crear(almacen: &mut Almacen) -> Self {
        Self {
            malla: almacen.crear_malla(&moldear_taller()),
        }
    }

    pub fn poner(&self, escena: &mut Escena, modelos: &Modelos, tiempo: f32) {
        escena.agregar(self.malla, Mat4::IDENTITY);
        let terraza = forma_de_la_terraza(
            CIMA_DE_LA_TERRAZA,
            ANCHO_DE_LA_TERRAZA,
            ESTIRAMIENTO_DE_LA_TERRAZA,
            0.0,
        );
        escena.agregar(modelos.escenario.terraza_flotante, terraza);
        escena.agregar_varios(
            modelos.bidon,
            BIDONES
                .iter()
                .map(|(lugar, giro, tumbado)| forma_del_bidon(*lugar, *giro, *tumbado)),
        );
        escena.agregar_varios(
            modelos.escenario.anillo_de_riego,
            ANILLOS.iter().map(|(lugar, giro)| {
                Mat4::from_translation(*lugar)
                    * Mat4::from_rotation_y(*giro)
                    * Mat4::from_rotation_z(tiempo * GIRO_DE_LOS_ANILLOS)
                    * Mat4::from_scale(Vec3::splat(TAMANIO_DE_LOS_ANILLOS))
            }),
        );
    }

    pub fn luz_del_farol(intensidad: f32) -> Resplandor {
        let nucleo = [0.8 * intensidad, intensidad, 0.96 * intensidad];
        Resplandor::redondo(LAMPARA, RADIO_DEL_FAROL, COLOR_DEL_FAROL)
            .con_nucleo(nucleo, 0.3)
            .atenuado(intensidad)
    }
}

#[cfg(test)]
mod pruebas {
    use super::moldear_taller;

    #[test]
    fn el_atrezo_cabe_en_el_presupuesto_de_triangulos() {
        let taller = moldear_taller();
        let triangulos = taller.piezas[0].vertices.len() / 3;
        assert!(triangulos < 3000);
    }
}
