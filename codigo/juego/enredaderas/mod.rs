mod mallas;
#[cfg(test)]
mod pruebas;
mod zarza;

use std::f32::consts::FRAC_PI_3;

use glam::{Mat4, Quat, Vec3};

use mallas::{hoja, nudo, tallo};
pub use zarza::ramaje_de_zarza;

use crate::motor::{Almacen, Escena, IdModelo, Resplandor};
use crate::utilidades::avance_entre;

const SOLAPE: f32 = 1.08;
const NUDO_CADA: usize = 3;
const ANGULO_ENTRE_HOJAS: f32 = 2.4;
const INCLINACION_DE_LA_HOJA: f32 = FRAC_PI_3;
const ALETEO: f32 = 0.18;
const RITMO_DEL_ALETEO: f32 = 3.1;
const LARGO_MINIMO: f32 = 0.001;
const ORO_DE_LA_PUNTA: [f32; 4] = [1.0, 0.78, 0.26, 0.0];

#[derive(Default)]
pub struct Ramaje {
    pub tallos: Vec<Mat4>,
    pub nudos: Vec<Mat4>,
    pub hojas: Vec<Mat4>,
    pub brillos: Vec<Resplandor>,
}

#[derive(Clone, Copy)]
pub struct ModelosDeEnredadera {
    pub tallo: IdModelo,
    pub nudo: IdModelo,
    pub hoja: IdModelo,
}

impl ModelosDeEnredadera {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        Self {
            tallo: almacen.crear_malla(&tallo()),
            nudo: almacen.crear_malla(&nudo()),
            hoja: almacen.crear_malla(&hoja()),
        }
    }

    pub fn componer(&self, escena: &mut Escena, ramaje: Ramaje) {
        escena.agregar_varios(self.tallo, ramaje.tallos.into_iter());
        escena.agregar_varios(self.nudo, ramaje.nudos.into_iter());
        escena.agregar_varios(self.hoja, ramaje.hojas.into_iter());
        escena.agregar_resplandores(ramaje.brillos.into_iter());
    }
}

pub struct Trazado {
    pub tramos: usize,
    pub grosor: f32,
    pub punta: f32,
    pub hojas_cada: usize,
    pub largo_de_hoja: f32,
    pub crecimiento: f32,
    pub tiempo: f32,
    pub brillo_de_la_punta: f32,
}

pub fn trazar(camino: impl Fn(f32) -> Vec3, trazado: &Trazado, ramaje: &mut Ramaje) {
    let crecimiento = trazado.crecimiento.max(0.0);
    if crecimiento < LARGO_MINIMO || trazado.tramos == 0 {
        return;
    }
    let tramos = trazado.tramos;
    let puntos: Vec<Vec3> = (0..=tramos)
        .map(|indice| camino(indice as f32 / tramos as f32 * crecimiento))
        .collect();
    let cuerpo = 0.55 + 0.45 * crecimiento.min(1.0);
    let grosor_en = |avance: f32| trazado.grosor * cuerpo * (1.0 + (trazado.punta - 1.0) * avance);
    for (indice, par) in puntos.windows(2).enumerate() {
        let tramo = par[1] - par[0];
        let largo = tramo.length();
        if largo < LARGO_MINIMO {
            continue;
        }
        let tangente = tramo / largo;
        let avance = (indice as f32 + 0.5) / tramos as f32;
        let grosor = grosor_en(avance);
        let giro = Quat::from_rotation_arc(Vec3::Z, tangente);
        ramaje.tallos.push(Mat4::from_scale_rotation_translation(
            Vec3::new(grosor, grosor, largo * SOLAPE),
            giro,
            par[0].midpoint(par[1]),
        ));
        if indice > 0 && indice % NUDO_CADA == 0 {
            ramaje.nudos.push(Mat4::from_scale_rotation_translation(
                Vec3::splat(grosor),
                giro,
                par[0],
            ));
        }
        if trazado.hojas_cada > 0 && indice % trazado.hojas_cada == 1 {
            ramaje
                .hojas
                .push(hoja_en(par[0], giro, indice, avance, trazado));
        }
    }
    if trazado.brillo_de_la_punta > 0.0 {
        let punta = puntos[tramos];
        ramaje.brillos.push(
            Resplandor::redondo(punta, trazado.grosor * 2.2, ORO_DE_LA_PUNTA)
                .con_nucleo([1.0, 0.95, 0.7], 0.25)
                .atenuado(trazado.brillo_de_la_punta),
        );
    }
}

fn hoja_en(lugar: Vec3, giro: Quat, indice: usize, avance: f32, trazado: &Trazado) -> Mat4 {
    let aleteo = (trazado.tiempo * RITMO_DEL_ALETEO + indice as f32).sin() * ALETEO;
    let orientacion = giro
        * Quat::from_rotation_z(indice as f32 * ANGULO_ENTRE_HOJAS)
        * Quat::from_rotation_x(-(INCLINACION_DE_LA_HOJA + aleteo));
    let brote = avance_entre(trazado.crecimiento, 0.25, 0.9);
    let tamanio = trazado.largo_de_hoja * brote * (1.0 - 0.45 * avance);
    Mat4::from_scale_rotation_translation(
        Vec3::splat(tamanio.max(LARGO_MINIMO)),
        orientacion,
        lugar,
    )
}
