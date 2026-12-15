use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Quat, Vec3};

pub struct Camara {
    pub posicion: Vec3,
    pub objetivo: Vec3,
    pub campo_visual: f32,
    pub plano_cercano: f32,
    pub plano_lejano: f32,
    pub alabeo: f32,
}

impl Camara {
    pub fn vista_proyeccion(&self, aspecto: f32) -> Mat4 {
        let arriba = Quat::from_rotation_z(self.alabeo) * Vec3::Y;
        let vista = look_at_mat4(self.posicion, self.objetivo, arriba);
        let proyeccion = perspective(
            self.campo_visual,
            aspecto,
            self.plano_cercano,
            self.plano_lejano,
        );
        proyeccion * vista
    }
}

impl Default for Camara {
    fn default() -> Self {
        Self {
            posicion: Vec3::new(0.0, 0.0, 10.0),
            objetivo: Vec3::ZERO,
            campo_visual: 60f32.to_radians(),
            plano_cercano: 0.1,
            plano_lejano: 1000.0,
            alabeo: 0.0,
        }
    }
}
