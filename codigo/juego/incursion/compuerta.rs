use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Mat4, Quat, Vec2, Vec3};

use super::contacto::{Caja, Contacto, FACTOR_DE_PROFUNDIDAD, Marcas, distancia_en_z};
use crate::utilidades::avance_entre;

pub const FACTOR_DE_LA_COMPUERTA: f32 = 0.72;
pub const INICIO_DEL_CIERRE: f32 = -230.0;
pub const FIN_DEL_CIERRE: f32 = -110.0;
const AVISO_DEL_CIERRE: f32 = -152.0;
const ALCANCE_HORIZONTAL: f32 = 34.0;
const ALCANCE_VERTICAL: f32 = 24.0;
const GROSOR: f32 = 2.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ranura {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug)]
pub struct Compuerta {
    pub z: f32,
    z_anterior: f32,
    ranura: Ranura,
    hueco: f32,
    ancho: f32,
    marcas: Marcas,
}

pub struct Hoja {
    pub caja: Caja,
    pub forma: Mat4,
    pub filo: Vec3,
    pub baliza: Vec3,
}

impl Compuerta {
    pub fn nueva(z: f32, ranura: Ranura, hueco: f32, ancho: f32) -> Self {
        Self {
            z,
            z_anterior: z,
            ranura,
            hueco,
            ancho,
            marcas: Marcas::default(),
        }
    }

    pub fn avanzar(&mut self, recorrido: f32) {
        self.z_anterior = self.z;
        self.z += recorrido;
    }

    pub fn cierre(&self) -> f32 {
        avance_entre(self.z, INICIO_DEL_CIERRE, FIN_DEL_CIERRE)
    }

    pub fn esta_por_cerrar(&self) -> bool {
        self.z > AVISO_DEL_CIERRE && self.z < FIN_DEL_CIERRE
    }

    #[cfg(test)]
    pub fn centro_del_hueco(&self) -> Vec2 {
        match self.ranura {
            Ranura::Vertical => Vec2::new(self.hueco, 0.0),
            Ranura::Horizontal => Vec2::new(0.0, self.hueco),
        }
    }

    pub fn ranura(&self) -> Ranura {
        self.ranura
    }

    pub fn marcos(&self) -> [Mat4; 2] {
        [-1.0, 1.0].map(|lado| {
            let filo = self.hueco + lado * (self.ancho * 0.5 + 0.8);
            let (lugar, tamanio) = match self.ranura {
                Ranura::Vertical => (Vec2::new(filo, 0.0), Vec2::new(1.4, ALCANCE_VERTICAL * 2.0)),
                Ranura::Horizontal => (
                    Vec2::new(0.0, filo),
                    Vec2::new(ALCANCE_HORIZONTAL * 2.0, 1.4),
                ),
            };
            Mat4::from_scale_rotation_translation(
                tamanio.extend(1.4),
                Quat::IDENTITY,
                lugar.extend(self.z - GROSOR),
            )
        })
    }

    pub fn hojas(&self) -> [Hoja; 2] {
        [-1.0, 1.0].map(|lado| self.hoja(lado))
    }

    pub fn contacto(&mut self, lugar: Vec3, radio: f32) -> Option<Contacto> {
        let dz = distancia_en_z(self.z_anterior, self.z, lugar.z);
        let factor = match self.ranura {
            Ranura::Vertical => Vec3::new(FACTOR_DE_LA_COMPUERTA, 1.0, FACTOR_DE_PROFUNDIDAD),
            Ranura::Horizontal => Vec3::new(1.0, FACTOR_DE_LA_COMPUERTA, FACTOR_DE_PROFUNDIDAD),
        };
        let contacto = self.hojas().into_iter().find_map(|hoja| {
            let separacion = (lugar.truncate() - hoja.caja.centro.truncate()).extend(dz);
            hoja.caja.contacto(separacion, radio, factor)
        });
        self.marcas.filtrar(contacto)
    }

    pub fn absorbe(&self, punto: Vec3) -> bool {
        (punto.z - self.z).abs() <= GROSOR * 1.5
            && self.hojas().iter().any(|hoja| {
                let separacion = (punto - hoja.caja.centro).truncate().abs();
                separacion.cmple(hoja.caja.mitad.truncate()).all()
            })
    }

    fn hoja(&self, lado: f32) -> Hoja {
        let alcance = match self.ranura {
            Ranura::Vertical => ALCANCE_HORIZONTAL,
            Ranura::Horizontal => ALCANCE_VERTICAL,
        };
        let travesia = match self.ranura {
            Ranura::Vertical => ALCANCE_VERTICAL,
            Ranura::Horizontal => ALCANCE_HORIZONTAL,
        };
        let filo_cerrado = self.hueco + lado * self.ancho * 0.5;
        let largo = alcance - lado * filo_cerrado;
        let filo = filo_cerrado + lado * largo * (1.0 - self.cierre());
        let medio = filo + lado * largo * 0.5;
        let (eje, giro) = match (self.ranura, lado > 0.0) {
            (Ranura::Vertical, false) => (Vec2::X, 0.0),
            (Ranura::Vertical, true) => (Vec2::X, PI),
            (Ranura::Horizontal, false) => (Vec2::Y, FRAC_PI_2),
            (Ranura::Horizontal, true) => (Vec2::Y, -FRAC_PI_2),
        };
        let cruce = Vec2::new(eje.y, eje.x);
        let mitad = eje * largo * 0.5 + cruce * travesia;
        let afuera = (eje * (filo + lado * largo)).extend(self.z);
        Hoja {
            caja: Caja {
                centro: (eje * medio).extend(self.z),
                mitad: mitad.extend(GROSOR * 0.5),
            },
            forma: Mat4::from_scale_rotation_translation(
                Vec3::new(largo, travesia * 2.0, GROSOR),
                Quat::from_rotation_z(giro),
                afuera,
            ),
            filo: (eje * filo).extend(self.z + GROSOR * 0.6),
            baliza: (eje * filo + cruce * travesia * 0.45 * lado).extend(self.z + GROSOR * 0.7),
        }
    }
}
