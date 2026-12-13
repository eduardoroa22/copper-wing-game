use glam::Vec2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PerfilDeTunel {
    pub radio: Vec2,
    pub separacion: f32,
    pub fondo: f32,
    pub grosor: f32,
    pub tamanio_de_luz: f32,
    pub entrada: f32,
}

impl PerfilDeTunel {
    pub fn mezclar(self, otro: Self, avance: f32) -> Self {
        let mezcla = |uno: f32, dos: f32| uno + (dos - uno) * avance;
        Self {
            radio: self.radio.lerp(otro.radio, avance),
            separacion: mezcla(self.separacion, otro.separacion),
            fondo: mezcla(self.fondo, otro.fondo),
            grosor: mezcla(self.grosor, otro.grosor),
            tamanio_de_luz: mezcla(self.tamanio_de_luz, otro.tamanio_de_luz),
            entrada: mezcla(self.entrada, otro.entrada),
        }
    }
}

pub const PERFIL_SILOS: PerfilDeTunel = PerfilDeTunel {
    radio: Vec2::new(44.0, 30.0),
    separacion: 14.0,
    fondo: 11.0,
    grosor: 1.6,
    tamanio_de_luz: 1.3,
    entrada: -470.0,
};

pub const PERFIL_CONDUCTO: PerfilDeTunel = PerfilDeTunel {
    radio: Vec2::new(30.0, 20.5),
    separacion: 12.0,
    fondo: 12.6,
    grosor: 2.0,
    tamanio_de_luz: 1.1,
    entrada: -300.0,
};

pub const PERFIL_CAMARA: PerfilDeTunel = PerfilDeTunel {
    radio: Vec2::new(46.0, 31.0),
    separacion: 16.0,
    fondo: 16.6,
    grosor: 2.2,
    tamanio_de_luz: 1.5,
    entrada: -300.0,
};

pub const PERFIL_FUGA: PerfilDeTunel = PerfilDeTunel {
    radio: Vec2::new(34.0, 23.0),
    separacion: 13.0,
    fondo: 13.6,
    grosor: 2.0,
    tamanio_de_luz: 1.2,
    entrada: -300.0,
};
