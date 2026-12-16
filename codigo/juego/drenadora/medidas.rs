use glam::{Mat4, Quat, Vec3};

pub const TAMANIO: f32 = 92.0;
pub const VALVULA: Vec3 = Vec3::new(0.0, -0.12, 0.44);
pub const RADIO_DE_LA_VALVULA: f32 = 9.0;
pub const VISORES: [Vec3; 3] = [
    Vec3::new(-0.2, 0.08, 0.36),
    Vec3::new(0.0, 0.1, 0.38),
    Vec3::new(0.2, 0.08, 0.36),
];
pub const RADIO_DEL_VISOR: f32 = 6.5;
pub const SENSORES: [Vec3; 2] = [Vec3::new(-0.1, 0.19, 0.25), Vec3::new(0.1, 0.19, 0.25)];
pub const CHIMENEAS: [Vec3; 2] = [Vec3::new(-0.2, 0.24, -0.15), Vec3::new(0.2, 0.24, -0.15)];
pub const ANCLAJES: [Vec3; 4] = [
    Vec3::new(-0.33, -0.17, 0.28),
    Vec3::new(0.33, -0.17, 0.28),
    Vec3::new(-0.33, -0.17, -0.28),
    Vec3::new(0.33, -0.17, -0.28),
];
pub const MEDIO_CUERPO: Vec3 = Vec3::new(46.0, 22.0, 41.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Postura {
    pub lugar: Vec3,
    pub alabeo: f32,
    pub cabeceo: f32,
}

impl Postura {
    pub fn forma(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            Vec3::splat(TAMANIO),
            Quat::from_rotation_z(self.alabeo) * Quat::from_rotation_x(self.cabeceo),
            self.lugar,
        )
    }

    pub fn punto(&self, local: Vec3) -> Vec3 {
        self.forma().transform_point3(local)
    }

    pub fn blinda(&self, punto: Vec3) -> bool {
        ((punto - self.lugar) / MEDIO_CUERPO).length_squared() <= 1.0
    }

    pub fn aplasta(&self, nave: Vec3, radio: f32) -> bool {
        let separacion = (nave - self.lugar).abs();
        separacion.z <= MEDIO_CUERPO.z * 0.8
            && separacion.x <= MEDIO_CUERPO.x * 0.8
            && nave.y + radio >= self.lugar.y - MEDIO_CUERPO.y * 0.8
    }
}
