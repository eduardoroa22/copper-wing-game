use glam::{Mat4, Vec3};

pub const ALCANCE_DEL_RAYO: f32 = 150.0;
const GROSOR: f32 = 1.5;
const PERSISTENCIA: f32 = 0.14;

#[derive(Clone, Copy, Debug)]
pub struct Trayecto {
    pub origen: Vec3,
    pub rumbo: Vec3,
}

impl Trayecto {
    pub fn toca(&self, centro: Vec3, radio: f32) -> bool {
        let hacia = centro - self.origen;
        let avance = hacia.dot(self.rumbo);
        (0.0..=ALCANCE_DEL_RAYO).contains(&avance)
            && (hacia - self.rumbo * avance).length() <= radio + GROSOR
    }
}

#[derive(Default)]
pub struct Rayo {
    trayecto: Option<Trayecto>,
    brillo: f32,
    pulso: bool,
    tiempo: f32,
}

impl Rayo {
    pub fn pulsar(&mut self) {
        self.pulso = true;
        self.brillo = PERSISTENCIA;
    }

    pub fn actualizar(&mut self, nave: Mat4, boca: Vec3, destino: Vec3, delta: f32) {
        self.tiempo += delta;
        self.brillo = (self.brillo - delta).max(0.0);
        let origen = nave.transform_point3(boca);
        self.trayecto = (self.brillo > 0.0).then(|| Trayecto {
            origen,
            rumbo: (destino - origen).normalize_or(Vec3::NEG_Z),
        });
    }

    pub fn tomar_el_pulso(&mut self) -> Option<Trayecto> {
        std::mem::take(&mut self.pulso)
            .then_some(self.trayecto)
            .flatten()
    }

    pub fn visible(&self) -> Option<(Trayecto, f32, f32)> {
        self.trayecto
            .map(|trayecto| (trayecto, self.brillo / PERSISTENCIA, self.tiempo))
    }
}
