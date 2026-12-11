use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Mat4, Vec2, Vec3};

use super::contacto::{Caja, Contacto, FACTOR_DE_PROFUNDIDAD, Marcas, distancia_en_z};

pub const FACTOR_DEL_RODILLO: f32 = 0.70;
pub const RADIO_DE_LAS_PUAS: f32 = 4.2;
const LARGO: f32 = 200.0;
const RITMO_DE_GIRO: f32 = 5.0;
const RIEL_LATERAL: f32 = 24.5;
const RIEL_SUPERIOR: f32 = 17.0;
const GROSOR_DEL_RIEL: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Barrido {
    EnAltura,
    EnAnchura,
}

#[derive(Clone, Copy, Debug)]
pub struct Rodillo {
    pub z: f32,
    z_anterior: f32,
    barrido: Barrido,
    centro: f32,
    amplitud: f32,
    periodo: f32,
    fase: f32,
    tiempo: f32,
    marcas: Marcas,
}

impl Rodillo {
    pub fn nuevo(z: f32, barrido: Barrido, centro: f32, amplitud: f32, periodo: f32) -> Self {
        Self {
            z,
            z_anterior: z,
            barrido,
            centro,
            amplitud,
            periodo,
            fase: 0.0,
            tiempo: 0.0,
            marcas: Marcas::default(),
        }
    }

    pub fn avanzar(&mut self, recorrido: f32, delta: f32) {
        self.z_anterior = self.z;
        self.z += recorrido;
        self.tiempo += delta;
    }

    #[cfg(test)]
    pub fn barrido(&self) -> Barrido {
        self.barrido
    }

    pub fn lugar_dentro_de(&self, segundos: f32) -> f32 {
        let angulo = TAU * (self.tiempo + segundos) / self.periodo + self.fase;
        self.centro + self.amplitud * angulo.sin()
    }

    pub fn eje_en(&self, lugar: f32) -> Vec2 {
        match self.barrido {
            Barrido::EnAltura => Vec2::new(0.0, lugar),
            Barrido::EnAnchura => Vec2::new(lugar, 0.0),
        }
    }

    pub fn contacto(&mut self, lugar: Vec3, radio: f32) -> Option<Contacto> {
        let dz = distancia_en_z(self.z_anterior, self.z, lugar.z);
        let eje = self.eje_en(self.lugar_dentro_de(0.0));
        let caja = Caja {
            centro: eje.extend(self.z),
            mitad: self.mitades(),
        };
        let separacion = match self.barrido {
            Barrido::EnAltura => Vec3::new(0.0, lugar.y - eje.y, dz),
            Barrido::EnAnchura => Vec3::new(lugar.x - eje.x, 0.0, dz),
        };
        let factor = match self.barrido {
            Barrido::EnAltura => Vec3::new(1.0, FACTOR_DEL_RODILLO, FACTOR_DE_PROFUNDIDAD),
            Barrido::EnAnchura => Vec3::new(FACTOR_DEL_RODILLO, 1.0, FACTOR_DE_PROFUNDIDAD),
        };
        self.marcas
            .filtrar(caja.contacto(separacion, radio, factor))
    }

    pub fn absorbe(&self, punto: Vec3) -> bool {
        let eje = self.eje_en(self.lugar_dentro_de(0.0));
        let cruce = match self.barrido {
            Barrido::EnAltura => (punto.y - eje.y).abs(),
            Barrido::EnAnchura => (punto.x - eje.x).abs(),
        };
        (punto.z - self.z).abs() <= RADIO_DE_LAS_PUAS && cruce <= RADIO_DE_LAS_PUAS * 0.8
    }

    pub fn forma(&self) -> Mat4 {
        let eje = self.eje_en(self.lugar_dentro_de(0.0)).extend(self.z);
        let giro = Mat4::from_rotation_x(self.tiempo * RITMO_DE_GIRO);
        match self.barrido {
            Barrido::EnAltura => Mat4::from_translation(eje) * giro,
            Barrido::EnAnchura => {
                Mat4::from_translation(eje) * Mat4::from_rotation_z(FRAC_PI_2) * giro
            }
        }
    }

    pub fn rieles(&self) -> [Mat4; 2] {
        let recorrido = 2.0 * (self.amplitud + RADIO_DE_LAS_PUAS);
        [-1.0, 1.0].map(|lado| match self.barrido {
            Barrido::EnAltura => Mat4::from_scale_rotation_translation(
                Vec3::new(GROSOR_DEL_RIEL, recorrido, GROSOR_DEL_RIEL),
                glam::Quat::IDENTITY,
                Vec3::new(lado * RIEL_LATERAL, self.centro, self.z),
            ),
            Barrido::EnAnchura => Mat4::from_scale_rotation_translation(
                Vec3::new(recorrido, GROSOR_DEL_RIEL, GROSOR_DEL_RIEL),
                glam::Quat::IDENTITY,
                Vec3::new(self.centro, lado * RIEL_SUPERIOR, self.z),
            ),
        })
    }

    pub fn soportes(&self) -> [Mat4; 4] {
        let alcance = self.amplitud + RADIO_DE_LAS_PUAS + 0.8;
        std::array::from_fn(|indice| {
            let lado = if indice < 2 { -1.0 } else { 1.0 };
            let punta = if indice % 2 == 0 { -1.0 } else { 1.0 };
            let lugar = match self.barrido {
                Barrido::EnAltura => {
                    Vec3::new(lado * RIEL_LATERAL, self.centro + punta * alcance, self.z)
                }
                Barrido::EnAnchura => {
                    Vec3::new(self.centro + punta * alcance, lado * RIEL_SUPERIOR, self.z)
                }
            };
            Mat4::from_scale_rotation_translation(Vec3::splat(1.6), glam::Quat::IDENTITY, lugar)
        })
    }

    pub fn extremos(&self) -> [Vec3; 2] {
        let lugar = self.lugar_dentro_de(0.0);
        [-1.0, 1.0].map(|lado| match self.barrido {
            Barrido::EnAltura => Vec3::new(lado * RIEL_LATERAL, lugar, self.z),
            Barrido::EnAnchura => Vec3::new(lugar, lado * RIEL_SUPERIOR, self.z),
        })
    }

    fn mitades(&self) -> Vec3 {
        match self.barrido {
            Barrido::EnAltura => Vec3::new(LARGO, RADIO_DE_LAS_PUAS, RADIO_DE_LAS_PUAS),
            Barrido::EnAnchura => Vec3::new(RADIO_DE_LAS_PUAS, LARGO, RADIO_DE_LAS_PUAS),
        }
    }
}
