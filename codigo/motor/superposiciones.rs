use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Mira {
    pub cercana: Vec3,
    pub lejana: Vec3,
    pub alerta: f32,
    pub acierto: f32,
    pub retroceso: f32,
    pub derribo: f32,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Secuestro {
    pub tiempo: f32,
    pub opacidad: f32,
    pub interferencia: f32,
    pub compacto: bool,
}
