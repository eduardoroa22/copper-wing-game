use glam::{Mat4, Vec2, Vec3};

use super::luces_de_la_cosechadora::luces_de_la_cosechadora;
use crate::motor::Resplandor;

const LUGAR_LEJANO: Vec3 = Vec3::new(36.0, 34.0, -300.0);
const TAMANIO_LEJANO: f32 = 215.0;
const OJO_DE_LA_CAMARA: Vec3 = Vec3::new(0.0, 2.0, 9.0);
const TAMANIO_DE_CERCA: f32 = 150.0;
const LUGAR_DE_CERCA: Vec3 = Vec3::new(0.0, 8.0, -165.0);
const DURACION_DE_RETIRADA: f32 = 8.0;
const INCLINACION_AL_RETIRARSE: f32 = 0.22;
const EJE_DEL_TAMBOR: Vec3 = Vec3::new(0.0, -0.0335, 0.405);
const ENCAJE_DEL_TAMBOR: f32 = 0.2359;
pub const BOCA_DEL_MODELO: Vec3 = Vec3::new(0.0, -25.0 / TAMANIO_DE_CERCA, 0.5);

pub fn forma_del_tambor(casco: Mat4, giro: f32) -> Mat4 {
    casco
        * Mat4::from_translation(EJE_DEL_TAMBOR)
        * Mat4::from_rotation_x(giro)
        * Mat4::from_scale(Vec3::splat(ENCAJE_DEL_TAMBOR))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Etapa {
    Lejana,
    Asedio,
    Interior,
    Retirada,
}

pub struct Cosechadora {
    etapa: Etapa,
    tiempo_en_etapa: f32,
}

impl Cosechadora {
    pub fn nueva() -> Self {
        Self {
            etapa: Etapa::Lejana,
            tiempo_en_etapa: 0.0,
        }
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.tiempo_en_etapa += delta;
        if self.etapa == Etapa::Retirada && self.tiempo_en_etapa >= DURACION_DE_RETIRADA {
            self.pasar_a(Etapa::Lejana);
        }
    }

    pub fn etapa(&self) -> Etapa {
        self.etapa
    }

    pub fn esta_a_la_vista(&self) -> bool {
        matches!(self.etapa, Etapa::Lejana | Etapa::Retirada)
    }

    pub fn asediar(&mut self) {
        self.pasar_a(Etapa::Asedio);
    }

    pub fn tragar(&mut self) {
        self.pasar_a(Etapa::Interior);
    }

    pub fn retirarse(&mut self) {
        self.pasar_a(Etapa::Retirada);
    }

    pub fn tiempo_en_etapa(&self) -> f32 {
        self.tiempo_en_etapa
    }

    pub fn resplandores(&self, centro_de_camara: Vec2) -> Vec<Resplandor> {
        let camara = centro_de_camara.extend(0.0) + OJO_DE_LA_CAMARA;
        let forma = self.transformacion(centro_de_camara);
        luces_de_la_cosechadora(forma, self.tiempo_en_etapa, camara)
    }

    pub fn lejania(&self) -> f32 {
        1.0 - self.cercania()
    }

    pub fn transformacion(&self, centro_de_camara: Vec2) -> Mat4 {
        let cercania = self.cercania();
        let lejos = LUGAR_LEJANO + centro_de_camara.extend(0.0);
        let tamanio = TAMANIO_LEJANO + (TAMANIO_DE_CERCA - TAMANIO_LEJANO) * cercania;
        let inclinacion = match self.etapa {
            Etapa::Retirada => INCLINACION_AL_RETIRARSE * (1.0 - cercania),
            _ => 0.0,
        };
        Mat4::from_translation(lejos.lerp(LUGAR_DE_CERCA, cercania))
            * Mat4::from_rotation_z(inclinacion)
            * Mat4::from_scale(Vec3::splat(tamanio))
    }

    fn cercania(&self) -> f32 {
        let suavizar = |avance: f32| avance * avance * (3.0 - 2.0 * avance);
        match self.etapa {
            Etapa::Lejana => 0.0,
            Etapa::Retirada => {
                1.0 - suavizar((self.tiempo_en_etapa / DURACION_DE_RETIRADA).min(1.0))
            }
            Etapa::Asedio | Etapa::Interior => 1.0,
        }
    }

    fn pasar_a(&mut self, etapa: Etapa) {
        self.etapa = etapa;
        self.tiempo_en_etapa = 0.0;
    }
}
