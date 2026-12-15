use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::modelos_del_interior::{Lienzo, Parte};
use crate::juego::resaltes::RESALTE_DE_SEMILLA;
use crate::motor::{Resalte, Resplandor};

const RADIO: f32 = 17.0;
const AROS: usize = 3;
const TRAMOS_POR_ARO: usize = 18;
const GROSOR_DEL_ARO: f32 = 0.7;
const GIRO_DE_LOS_AROS: f32 = 0.5;
const SEMILLAS: usize = 26;
const TAMANIO_DE_LA_SEMILLA: f32 = 4.2;
const GIRO_DE_LAS_SEMILLAS: f32 = 1.1;
const GIRO_AUREO: f32 = 2.399_963;
const TEMBLOR_AL_FALLAR: f32 = 2.2;
const COLOR_DEL_CAMPO: [f32; 4] = [1.0, 0.7, 0.2, 0.22];

pub fn componer_la_esfera(centro: Vec3, firmeza: f32, tiempo: f32, lienzo: &mut impl Lienzo) {
    let fallo = 1.0 - firmeza;
    let temblor = Vec3::new((tiempo * 31.0).sin(), (tiempo * 37.0).cos(), 0.0)
        * TEMBLOR_AL_FALLAR
        * fallo
        * fallo;
    let centro = centro + temblor;
    for aro in 0..AROS {
        let giro = giro_del_aro(aro, tiempo);
        for tramo in 0..TRAMOS_POR_ARO {
            lienzo.poner(
                Parte::Riel,
                tramo_del_aro(centro, giro, tramo),
                Resalte::NEUTRO,
            );
        }
    }
    for semilla in 0..SEMILLAS {
        lienzo.poner(
            Parte::Semilla,
            forma_de_la_semilla(centro, semilla, fallo, tiempo),
            RESALTE_DE_SEMILLA,
        );
    }
    let latido = 0.8 + 0.2 * (tiempo * (3.0 + 9.0 * fallo)).sin();
    lienzo.brillar(Resplandor::redondo(centro, RADIO * 1.35, COLOR_DEL_CAMPO).atenuado(latido));
}

fn giro_del_aro(aro: usize, tiempo: f32) -> Quat {
    let inicial = aro as f32 * TAU / (2.0 * AROS as f32);
    Quat::from_rotation_z(inicial) * Quat::from_rotation_y(tiempo * GIRO_DE_LOS_AROS + inicial)
}

fn tramo_del_aro(centro: Vec3, giro: Quat, tramo: usize) -> Mat4 {
    let angulo = tramo as f32 / TRAMOS_POR_ARO as f32 * TAU;
    let largo = TAU * RADIO / TRAMOS_POR_ARO as f32;
    let lugar = centro + giro * (Vec3::new(angulo.cos(), angulo.sin(), 0.0) * RADIO);
    Mat4::from_scale_rotation_translation(
        Vec3::new(GROSOR_DEL_ARO, largo, GROSOR_DEL_ARO),
        giro * Quat::from_rotation_z(angulo),
        lugar,
    )
}

fn forma_de_la_semilla(centro: Vec3, indice: usize, fallo: f32, tiempo: f32) -> Mat4 {
    let parte = (indice as f32 + 0.5) / SEMILLAS as f32;
    let altura = 1.0 - 2.0 * parte;
    let ancho = (1.0 - altura * altura).sqrt();
    let giro = indice as f32 * GIRO_AUREO + tiempo * GIRO_DE_LAS_SEMILLAS * (1.0 + fallo * 2.0);
    let hondura = RADIO * (0.35 + 0.4 * (indice as f32 * 0.37).fract());
    let lugar = centro + Vec3::new(giro.cos() * ancho, altura, giro.sin() * ancho) * hondura;
    Mat4::from_scale_rotation_translation(
        Vec3::splat(TAMANIO_DE_LA_SEMILLA),
        Quat::from_rotation_y(giro) * Quat::from_rotation_x(tiempo + indice as f32),
        lugar,
    )
}

#[cfg(test)]
mod pruebas {
    use super::{AROS, RADIO, SEMILLAS, TRAMOS_POR_ARO, componer_la_esfera};
    use crate::juego::incursion::modelos_del_interior::{Lienzo, Parte};
    use crate::motor::{Resalte, Resplandor};
    use glam::{Mat4, Vec3};

    #[derive(Default)]
    struct Cuenta {
        aros: usize,
        semillas: Vec<Vec3>,
    }

    impl Lienzo for Cuenta {
        fn poner(&mut self, parte: Parte, forma: Mat4, _: Resalte) {
            match parte {
                Parte::Riel => self.aros += 1,
                Parte::Semilla => self.semillas.push(forma.w_axis.truncate()),
                _ => {}
            }
        }

        fn brillar(&mut self, _: Resplandor) {}
    }

    #[test]
    fn las_semillas_giran_dentro_de_la_jaula() {
        let centro = Vec3::NEG_Z * 205.0;
        for tiempo in [0.0, 1.7, 9.3] {
            let mut cuenta = Cuenta::default();
            componer_la_esfera(centro, 1.0, tiempo, &mut cuenta);
            assert_eq!(cuenta.aros, AROS * TRAMOS_POR_ARO);
            assert_eq!(cuenta.semillas.len(), SEMILLAS);
            let dentro = |lugar: &Vec3| lugar.distance(centro) < RADIO * 0.8;
            assert!(cuenta.semillas.iter().all(dentro));
        }
    }
}
