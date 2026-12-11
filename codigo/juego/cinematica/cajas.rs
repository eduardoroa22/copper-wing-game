use glam::{Quat, Vec3};

use super::taller::{ACERO, CAJAS, FLEJE, OXIDO};
use crate::motor::{Moldeador, Tinte};

const TABLA_DE_CAJA: Tinte = Tinte::mate([160, 118, 72]);
const TABLA_DE_CAJA_OSCURA: Tinte = Tinte::mate([134, 96, 56]);
const FONDO_DE_CAJA: Tinte = Tinte::mate([62, 42, 26]);
const OXIDO_OSCURO: Tinte = Tinte::mate([92, 28, 18]);
const LISTONES: usize = 3;
const HUECO_ENTRE_LISTONES: f32 = 0.05;
const GROSOR_DEL_MARCO: f32 = 0.12;
const RELIEVE_DE_LOS_LISTONES: f32 = 0.03;
const SALIENTE_DEL_MARCO: f32 = 0.51;
const CARAS_LATERALES: [(Vec3, Vec3); 4] = [
    (Vec3::X, Vec3::Z),
    (Vec3::NEG_X, Vec3::Z),
    (Vec3::Z, Vec3::X),
    (Vec3::NEG_Z, Vec3::X),
];
const ESQUINAS: [(f32, f32); 4] = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)];

struct Apoyo {
    centro: Vec3,
    giro: Quat,
}

impl Apoyo {
    fn poner(&self, moldeador: &mut Moldeador, tinte: Tinte, local: Vec3, tamanio: Vec3) {
        moldeador.caja(tinte, self.centro + self.giro * local, tamanio, self.giro);
    }
}

pub fn moldear_cajas(moldeador: &mut Moldeador) {
    for (base, lado, giro) in CAJAS {
        let apoyo = Apoyo {
            centro: base + Vec3::Y * lado * 0.5,
            giro: Quat::from_rotation_y(giro),
        };
        apoyo.poner(
            moldeador,
            FONDO_DE_CAJA,
            Vec3::ZERO,
            Vec3::splat(lado * 0.96),
        );
        poner_listones(moldeador, &apoyo, lado);
        poner_marco(moldeador, &apoyo, lado);
    }
}

fn poner_listones(moldeador: &mut Moldeador, apoyo: &Apoyo, lado: f32) {
    let interior = lado * (1.0 - 2.0 * GROSOR_DEL_MARCO);
    let hueco = HUECO_ENTRE_LISTONES * lado;
    let alto = (interior - hueco * (LISTONES - 1) as f32) / LISTONES as f32;
    let relieve = RELIEVE_DE_LOS_LISTONES * lado;
    let afuera = lado * 0.5 - relieve * 0.5;
    for liston in 0..LISTONES {
        let desplazamiento = -interior * 0.5 + alto * 0.5 + liston as f32 * (alto + hueco);
        for (cara, (normal, ancho)) in CARAS_LATERALES.into_iter().enumerate() {
            let local = normal * afuera + Vec3::Y * desplazamiento;
            let tamanio = ancho * interior + Vec3::Y * alto + normal.abs() * relieve;
            apoyo.poner(moldeador, tono_de(liston + cara), local, tamanio);
        }
        let local = Vec3::Y * afuera + Vec3::Z * desplazamiento;
        let tamanio = Vec3::X * interior + Vec3::Z * alto + Vec3::Y * relieve;
        apoyo.poner(moldeador, tono_de(liston + 1), local, tamanio);
    }
}

fn tono_de(indice: usize) -> Tinte {
    [TABLA_DE_CAJA, TABLA_DE_CAJA_OSCURA][indice % 2]
}

fn poner_marco(moldeador: &mut Moldeador, apoyo: &Apoyo, lado: f32) {
    let exterior = lado * SALIENTE_DEL_MARCO;
    let grosor = lado * GROSOR_DEL_MARCO;
    let borde = exterior - grosor * 0.5;
    let largo = exterior * 2.0;
    for (primero, segundo) in ESQUINAS {
        let vertical = Vec3::new(primero * borde, 0.0, segundo * borde);
        apoyo.poner(moldeador, FLEJE, vertical, Vec3::new(grosor, largo, grosor));
        let a_lo_ancho = Vec3::new(0.0, primero * borde, segundo * borde);
        apoyo.poner(
            moldeador,
            FLEJE,
            a_lo_ancho,
            Vec3::new(largo, grosor, grosor),
        );
        let a_lo_hondo = Vec3::new(primero * borde, segundo * borde, 0.0);
        apoyo.poner(
            moldeador,
            FLEJE,
            a_lo_hondo,
            Vec3::new(grosor, grosor, largo),
        );
    }
}

pub fn caja_de_herramientas(moldeador: &mut Moldeador, centro: Vec3, giro: f32) {
    let apoyo = Apoyo {
        centro,
        giro: Quat::from_rotation_y(giro),
    };
    apoyo.poner(
        moldeador,
        OXIDO,
        Vec3::Y * -0.04,
        Vec3::new(0.6, 0.27, 0.35),
    );
    apoyo.poner(
        moldeador,
        OXIDO_OSCURO,
        Vec3::Y * 0.135,
        Vec3::new(0.62, 0.09, 0.37),
    );
    apoyo.poner(
        moldeador,
        ACERO,
        Vec3::Y * 0.235,
        Vec3::new(0.3, 0.035, 0.04),
    );
    for lado in [-1.0, 1.0] {
        let poste = Vec3::new(0.13 * lado, 0.2, 0.0);
        apoyo.poner(moldeador, ACERO, poste, Vec3::new(0.035, 0.06, 0.035));
        let cierre = Vec3::new(0.19 * lado, 0.07, 0.18);
        apoyo.poner(moldeador, ACERO, cierre, Vec3::new(0.05, 0.08, 0.02));
    }
}
