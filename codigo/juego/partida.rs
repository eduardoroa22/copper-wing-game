use glam::{Mat4, Vec3};

use super::campo_de_silos::CampoDeSilos;
use super::nave::Nave;
use crate::motor::{Almacen, Ambiente, Camara, Entrada, Escena, IdModelo, Juego};
use crate::utilidades::Resultado;

const VELOCIDAD_DE_AVANCE: f32 = 55.0;
const SEGUIMIENTO_DE_CAMARA: f32 = 0.55;
const DISTANCIA_DE_CAMARA: f32 = 8.5;
const ALTURA_DE_CAMARA: f32 = 1.9;
const DISTANCIA_DE_MIRA: f32 = 30.0;
const CAMPO_VISUAL_EN_GRADOS: f32 = 58.0;
const DISTANCIA_DE_NIEBLA: f32 = 430.0;
const COLOR_DE_NIEBLA: Vec3 = Vec3::new(0.86, 0.33, 0.10);
const DIRECCION_DE_LUZ: Vec3 = Vec3::new(0.25, 0.55, -0.8);
const LUGAR_DE_LA_COSECHADORA: Vec3 = Vec3::new(40.0, 38.0, -360.0);
const TAMANIO_DE_LA_COSECHADORA: f32 = 230.0;

pub struct Partida {
    nave: Nave,
    silos: CampoDeSilos,
    modelo_de_nave: IdModelo,
    modelo_de_silo: IdModelo,
    modelo_de_cosechadora: IdModelo,
}

impl Partida {
    fn camara(&self) -> Camara {
        let seguimiento = (self.nave.posicion() * SEGUIMIENTO_DE_CAMARA).extend(0.0);
        Camara {
            posicion: seguimiento + Vec3::new(0.0, ALTURA_DE_CAMARA, DISTANCIA_DE_CAMARA),
            objetivo: seguimiento + Vec3::new(0.0, 0.0, -DISTANCIA_DE_MIRA),
            campo_visual: CAMPO_VISUAL_EN_GRADOS.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 900.0,
        }
    }

    fn transformacion_de_la_cosechadora() -> Mat4 {
        Mat4::from_translation(LUGAR_DE_LA_COSECHADORA)
            * Mat4::from_scale(Vec3::splat(TAMANIO_DE_LA_COSECHADORA))
    }
}

impl Juego for Partida {
    fn crear(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            nave: Nave::default(),
            silos: CampoDeSilos::nuevo(),
            modelo_de_nave: almacen.cargar_modelo("nave_cobre.glb")?,
            modelo_de_silo: almacen.cargar_modelo("silo_flotante.glb")?,
            modelo_de_cosechadora: almacen.cargar_modelo("cosechadora.glb")?,
        })
    }

    fn actualizar(&mut self, entrada: &Entrada, delta: f32) {
        self.nave.actualizar(entrada.direccion(), delta);
        self.silos.actualizar(VELOCIDAD_DE_AVANCE, delta);
    }

    fn componer(&self, escena: &mut Escena) {
        escena.camara = self.camara();
        escena.ambiente = Ambiente {
            direccion_de_luz: DIRECCION_DE_LUZ,
            color_de_niebla: COLOR_DE_NIEBLA,
            distancia_de_niebla: DISTANCIA_DE_NIEBLA,
        };
        escena.agregar(self.modelo_de_nave, self.nave.transformacion());
        escena.agregar(
            self.modelo_de_cosechadora,
            Self::transformacion_de_la_cosechadora(),
        );
        for transformacion in self.silos.transformaciones() {
            escena.agregar(self.modelo_de_silo, transformacion);
        }
    }
}
