use glam::{Mat4, Quat, Vec3};

use crate::utilidades::{Azar, punto_mas_cercano_del_segmento};

const RADIO_RELATIVO: f32 = 0.23;
const GIRO_MAXIMO: f32 = 0.35;
const VELOCIDAD_DE_EMPUJON: f32 = 22.0;
const GIRO_DE_EMPUJON: f32 = 5.0;
const DISPAROS_QUE_AGUANTA: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Papel {
    Obstaculo,
    Muralla,
    Decorado,
}

pub struct Silo {
    pub posicion: Vec3,
    pub papel: Papel,
    pub fue_golpeado: bool,
    pub aguante: u32,
    tamanio: f32,
    giro: f32,
    velocidad_de_giro: f32,
    inclinacion: f32,
    empujon: Vec3,
}

impl Silo {
    pub fn nuevo(
        azar: &mut Azar,
        papel: Papel,
        posicion: Vec3,
        tamanio: f32,
        inclinacion: f32,
    ) -> Self {
        Self {
            posicion,
            papel,
            fue_golpeado: false,
            aguante: DISPAROS_QUE_AGUANTA,
            tamanio,
            giro: azar.entre(0.0, std::f32::consts::TAU),
            velocidad_de_giro: azar.entre(-GIRO_MAXIMO, GIRO_MAXIMO),
            inclinacion,
            empujon: Vec3::ZERO,
        }
    }

    pub fn avanzar(&mut self, velocidad_de_avance: f32, delta: f32) {
        self.posicion += (Vec3::Z * velocidad_de_avance + self.empujon) * delta;
        self.giro += self.velocidad_de_giro * delta;
    }

    pub fn radio(&self) -> f32 {
        self.tamanio * RADIO_RELATIVO
    }

    pub fn punto_mas_cercano(&self, punto: Vec3) -> Vec3 {
        let eje = Vec3::new(-self.inclinacion.sin(), self.inclinacion.cos(), 0.0);
        let medio_eje = eje * (self.tamanio * 0.5 - self.radio()).max(0.0);
        punto_mas_cercano_del_segmento(punto, self.posicion - medio_eje, self.posicion + medio_eje)
    }

    pub fn toca(&self, punto: Vec3, radio: f32) -> bool {
        let alcance = self.radio() + radio;
        self.punto_mas_cercano(punto).distance_squared(punto) <= alcance * alcance
    }

    pub fn salir_despedido(&mut self, direccion: Vec3) {
        self.fue_golpeado = true;
        self.empujon = direccion.normalize_or(Vec3::NEG_Y) * VELOCIDAD_DE_EMPUJON;
        self.velocidad_de_giro = GIRO_DE_EMPUJON;
    }

    pub fn transformacion(&self) -> Mat4 {
        let rotacion = Quat::from_rotation_z(self.inclinacion) * Quat::from_rotation_y(self.giro);
        Mat4::from_scale_rotation_translation(Vec3::splat(self.tamanio), rotacion, self.posicion)
    }
}
