use glam::{Mat3, Quat, Vec2, Vec3};

use super::Camara;
use crate::utilidades::avance_entre;

const ASPECTO_DE_REFERENCIA: f32 = 16.0 / 9.0;
const COSENO_INVISIBLE: f32 = 0.12;
const COSENO_VISIBLE: f32 = 0.45;
const ALTURA_DEL_HORIZONTE: f32 = 0.08;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Cielo {
    pub guiniada: f32,
    pub cabeceo: f32,
    pub alabeo: f32,
}

impl Cielo {
    pub fn datos(&self, campo_visual: f32) -> [f32; 4] {
        let tangente = (campo_visual * 0.5).tan().max(0.01);
        let coseno = self.guiniada.cos();
        let visible = avance_entre(coseno, COSENO_INVISIBLE, COSENO_VISIBLE);
        let lado = self.guiniada.sin() / coseno.max(COSENO_INVISIBLE);
        [
            lado / tangente,
            self.cabeceo.tan() / tangente,
            self.alabeo,
            visible,
        ]
    }

    pub fn con_el_horizonte_de(camara: &Camara) -> Self {
        let hacia = (camara.objetivo - camara.posicion).normalize_or(Vec3::NEG_Z);
        let tangente = (camara.campo_visual * 0.5).tan().max(0.01);
        let caida = hacia.y / Vec2::new(hacia.x, hacia.z).length().max(COSENO_INVISIBLE);
        Self {
            cabeceo: (ALTURA_DEL_HORIZONTE * tangente + caida).atan(),
            alabeo: camara.alabeo,
            ..Self::default()
        }
    }

    pub fn horizonte(&self, campo_visual: f32) -> f32 {
        ALTURA_DEL_HORIZONTE - self.datos(campo_visual)[1]
    }

    pub fn proyectar(&self, centro: Vec2, campo_visual: f32) -> (Vec2, f32) {
        let tangente = (campo_visual * 0.5).tan().max(0.01);
        let escala = Vec2::new(tangente * ASPECTO_DE_REFERENCIA, tangente);
        let hacia = (centro * escala).extend(-1.0).normalize();
        let giro = Quat::from_rotation_y(self.guiniada)
            * Quat::from_rotation_x(self.cabeceo)
            * Quat::from_rotation_z(self.alabeo);
        let visto: Vec3 = Mat3::from_quat(giro).transpose() * hacia;
        let hondura = (-visto.z).max(COSENO_INVISIBLE);
        let visible = avance_entre(-visto.z, COSENO_INVISIBLE, COSENO_VISIBLE);
        (visto.truncate() / hondura / escala, visible)
    }
}

#[cfg(test)]
mod pruebas {
    use std::f32::consts::{FRAC_PI_2, PI};

    use glam::{Vec2, Vec3, Vec4};

    use super::Cielo;
    use crate::motor::Camara;

    const CAMPO: f32 = PI / 3.0;

    #[test]
    fn mirando_al_frente_el_cielo_no_cambia() {
        let cielo = Cielo::default();
        assert_eq!(cielo.datos(CAMPO), [0.0, 0.0, 0.0, 1.0]);
        let (lugar, visible) = cielo.proyectar(Vec2::new(-0.64, 0.6), CAMPO);
        assert!(lugar.abs_diff_eq(Vec2::new(-0.64, 0.6), 1e-4));
        assert_eq!(visible, 1.0);
    }

    #[test]
    fn el_horizonte_pintado_coincide_con_el_de_la_camara() {
        for altura in [-12.0, 0.0, 9.0] {
            let camara = Camara {
                posicion: Vec3::new(0.0, 5.0, 9.0),
                objetivo: Vec3::new(0.0, 5.0 + altura, -30.0),
                campo_visual: CAMPO,
                ..Camara::default()
            };
            let lejos = camara.vista_proyeccion(1.6) * Vec4::new(0.0, 5.0, -90_000.0, 1.0);
            let pintado = Cielo::con_el_horizonte_de(&camara).horizonte(CAMPO);
            assert!((lejos.y / lejos.w - pintado).abs() < 1e-3);
        }
    }

    #[test]
    fn al_girar_a_la_izquierda_el_sol_se_va_a_la_derecha_y_luego_se_apaga() {
        let girado = Cielo {
            guiniada: 0.4,
            ..Cielo::default()
        };
        assert!(girado.datos(CAMPO)[0] > 0.5);
        assert!(girado.proyectar(Vec2::ZERO, CAMPO).0.x > 0.2);
        for guiniada in [FRAC_PI_2, PI, -FRAC_PI_2] {
            let de_espaldas = Cielo {
                guiniada,
                ..Cielo::default()
            };
            assert_eq!(de_espaldas.datos(CAMPO)[3], 0.0);
            assert_eq!(de_espaldas.proyectar(Vec2::ZERO, CAMPO).1, 0.0);
        }
    }

    #[test]
    fn al_subir_el_morro_el_horizonte_baja() {
        let subiendo = Cielo {
            cabeceo: 0.3,
            ..Cielo::default()
        };
        assert!(subiendo.datos(CAMPO)[1] > 0.3);
        assert!(subiendo.proyectar(Vec2::ZERO, CAMPO).0.y < -0.3);
    }
}
