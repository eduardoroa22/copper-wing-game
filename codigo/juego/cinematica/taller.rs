use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Quat, Vec3};

use super::cajas::{caja_de_herramientas, moldear_cajas};
use super::farol::{farol_y_llave, moldear_lampara};
use super::herramientas::herramientas_del_banco;
use super::puestos::SUELO;
use crate::juego::escenario::forma_de_la_terraza;
use crate::juego::escenario::materiales::{self, LAMINA_DE_MATERIALES, veta};
use crate::juego::modelos::Modelos;
use crate::motor::{Almacen, DatosModelo, Escena, IdModelo, Retal, Revestidor};

const VETA_DEL_MARCO: usize = 3;
const VETA_DE_LA_CERCA: usize = 2;
pub const VETA_DEL_FLEJE: usize = 5;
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
const ANILLOS: [(Vec3, f32); 2] = [
    (Vec3::new(-60.0, 10.0, -140.0), 0.35),
    (Vec3::new(70.0, -5.0, -220.0), -0.5),
];
const TAMANIO_DE_LOS_ANILLOS: f32 = 0.5;
const GIRO_DE_LOS_ANILLOS: f32 = 0.1;

pub fn pieza(revestidor: &mut Revestidor, retal: Retal, centro: Vec3, tamanio: Vec3, giro: f32) {
    revestidor.caja(retal, centro, tamanio, Quat::from_rotation_y(giro));
}

fn plataforma(revestidor: &mut Revestidor) {
    let ancho = (FONDO_DE_LA_PLATAFORMA - JUNTA * (TABLAS - 1) as f32) / TABLAS as f32;
    let fondo = CENTRO_DE_LA_PLATAFORMA.z - FONDO_DE_LA_PLATAFORMA * 0.5;
    for tabla in 0..TABLAS {
        let retal = materiales::tabla(tabla * 5);
        let z = fondo + ancho * 0.5 + tabla as f32 * (ancho + JUNTA);
        let centro = Vec3::new(CENTRO_DE_LA_PLATAFORMA.x, CENTRO_DE_LA_PLATAFORMA.y, z);
        let largo = LARGO_DE_LA_PLATAFORMA - 0.15 * (tabla % 3) as f32;
        pieza(revestidor, retal, centro, Vec3::new(largo, 0.3, ancho), 0.0);
    }
    let medio = Vec3::new(LARGO_DE_LA_PLATAFORMA, 0.0, FONDO_DE_LA_PLATAFORMA) * 0.5;
    let largo_de_viga = Vec3::new(0.3, 0.4, FONDO_DE_LA_PLATAFORMA + 0.3);
    let largo_de_travesanio = Vec3::new(LARGO_DE_LA_PLATAFORMA, 0.4, 0.3);
    for lado in [-1.0, 1.0] {
        let viga = CENTRO_DE_LA_PLATAFORMA + Vec3::new(medio.x * lado, -0.12, 0.0);
        pieza(revestidor, veta(VETA_DEL_MARCO), viga, largo_de_viga, 0.0);
        let travesanio = CENTRO_DE_LA_PLATAFORMA + Vec3::new(0.0, -0.12, medio.z * lado);
        pieza(
            revestidor,
            veta(VETA_DEL_MARCO),
            travesanio,
            largo_de_travesanio,
            0.0,
        );
    }
    let pilote = Vec3::new(0.22, ALTO_DE_LOS_PILOTES, 0.22);
    for x in [-1.0, -0.33, 0.33, 1.0] {
        for z in [-1.0, 0.0, 1.0] {
            let lugar = Vec3::new(medio.x * x, -ALTO_DE_LOS_PILOTES * 0.5, medio.z * z);
            pieza(
                revestidor,
                veta(VETA_DEL_MARCO),
                CENTRO_DE_LA_PLATAFORMA + lugar,
                pilote,
                0.0,
            );
        }
    }
}

fn cerca(revestidor: &mut Revestidor) {
    let atras = -4.85;
    for poste in 0..9 {
        let x = -6.8 + poste as f32 * 1.7;
        pieza(
            revestidor,
            veta(VETA_DE_LA_CERCA + poste),
            Vec3::new(x, SUELO + 0.55, atras),
            Vec3::new(0.12, 1.1, 0.12),
            0.0,
        );
    }
    for poste in 1..4 {
        let z = atras + poste as f32 * 1.4;
        pieza(
            revestidor,
            veta(VETA_DE_LA_CERCA + poste),
            Vec3::new(-6.8, SUELO + 0.55, z),
            Vec3::new(0.12, 1.1, 0.12),
            0.0,
        );
    }
    for altura in [0.4, 0.78] {
        let y = SUELO + altura;
        pieza(
            revestidor,
            veta(VETA_DE_LA_CERCA),
            Vec3::new(0.0, y, atras),
            Vec3::new(13.8, 0.09, 0.05),
            0.0,
        );
        pieza(
            revestidor,
            veta(VETA_DE_LA_CERCA),
            Vec3::new(-6.8, y, atras + 2.1),
            Vec3::new(0.05, 0.09, 4.2),
            0.0,
        );
    }
}

fn banco(revestidor: &mut Revestidor) {
    pieza(
        revestidor,
        materiales::tabla(1),
        BANCO + Vec3::Y * 0.89,
        Vec3::new(2.4, 0.12, 0.9),
        0.0,
    );
    pieza(
        revestidor,
        veta(VETA_DEL_FLEJE),
        BANCO + Vec3::Y * 0.3,
        Vec3::new(2.2, 0.05, 0.8),
        0.0,
    );
    for (x, z) in [(-1.1, -0.35), (1.1, -0.35), (-1.1, 0.35), (1.1, 0.35)] {
        pieza(
            revestidor,
            veta(VETA_DEL_FLEJE),
            BANCO + Vec3::new(x, 0.42, z),
            Vec3::new(0.1, 0.84, 0.1),
            0.0,
        );
    }
    let tablero = BANCO.y + 0.95;
    for (x, z, giro) in [(-0.65, -0.05, 0.1), (0.5, 0.1, -0.25)] {
        let caja = Vec3::new(BANCO.x + x, tablero + 0.175, BANCO.z + z);
        caja_de_herramientas(revestidor, caja, giro);
    }
    herramientas_del_banco(revestidor, BANCO.with_y(tablero));
}

fn moldear_taller() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    plataforma(&mut revestidor);
    cerca(&mut revestidor);
    banco(&mut revestidor);
    moldear_cajas(&mut revestidor);
    farol_y_llave(&mut revestidor);
    revestidor.terminar()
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
    lampara: IdModelo,
}

impl Taller {
    pub fn crear(almacen: &mut Almacen) -> Self {
        Self {
            malla: almacen.crear_malla_revestida(&moldear_taller(), LAMINA_DE_MATERIALES),
            lampara: almacen.crear_malla(&moldear_lampara()),
        }
    }

    pub fn poner(&self, escena: &mut Escena, modelos: &Modelos, tiempo: f32) {
        escena.agregar(self.malla, Mat4::IDENTITY);
        escena.agregar(self.lampara, Mat4::IDENTITY);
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
