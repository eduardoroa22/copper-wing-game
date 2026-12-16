use glam::{Mat4, Quat, Vec3};

pub const TAMANIO: f32 = 92.0;
pub const VALVULA: Vec3 = Vec3::new(-0.011, -0.098, 0.49);
pub const RADIO_DE_LA_VALVULA: f32 = 9.0;
pub const VISORES: [Vec3; 3] = [
    Vec3::new(-0.121, 0.071, 0.3),
    Vec3::new(0.01, 0.069, 0.32),
    Vec3::new(0.141, 0.071, 0.29),
];
pub const RADIO_DEL_VISOR: f32 = 6.0;
pub const SENSORES: [Vec3; 2] = [
    Vec3::new(-0.047, 0.147, 0.27),
    Vec3::new(0.078, 0.146, 0.263),
];
pub const CHIMENEAS: [Vec3; 2] = [
    Vec3::new(-0.199, 0.22, -0.03),
    Vec3::new(0.195, 0.22, -0.039),
];
pub const ANCLAJES: [Vec3; 4] = [
    Vec3::new(-0.337, -0.205, 0.354),
    Vec3::new(0.323, -0.205, 0.363),
    Vec3::new(-0.397, -0.205, -0.292),
    Vec3::new(0.405, -0.205, -0.281),
];
const ALTURA_DEL_ANILLO: f32 = 2.5;
const RADIO_DEL_ANILLO: f32 = 43.0;
const RADIO_DE_LA_CUPULA: f32 = 28.5;
pub const MEDIO_CUERPO: Vec3 = Vec3::new(46.0, 20.5, 45.0);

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
        let local = punto - self.lugar;
        let en_planta = local.x.hypot(local.z);
        if local.y <= ALTURA_DEL_ANILLO {
            return local.y >= -MEDIO_CUERPO.y && en_planta <= RADIO_DEL_ANILLO;
        }
        (en_planta / RADIO_DE_LA_CUPULA).hypot(local.y / MEDIO_CUERPO.y) <= 1.0
    }

    pub fn aplasta(&self, nave: Vec3, radio: f32) -> bool {
        let separacion = (nave - self.lugar).abs();
        separacion.z <= MEDIO_CUERPO.z * 0.8
            && separacion.x <= MEDIO_CUERPO.x * 0.8
            && nave.y + radio >= self.lugar.y - MEDIO_CUERPO.y * 0.8
    }
}
