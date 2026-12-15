use glam::{Mat4, Quat, Vec3};

pub const TAMANIO: f32 = 44.0;
pub const RADIO_DEL_CASCO: f32 = 10.0;
pub const RADIO_DEL_NUCLEO: f32 = 8.5;
pub const EJE_DEL_RODILLO: Vec3 = Vec3::new(0.0, 0.126, 0.351);
pub const OJO: Vec3 = Vec3::new(0.0, 0.365, 0.145);
pub const FAROS: [Vec3; 2] = [Vec3::new(-0.35, 0.2, 0.12), Vec3::new(0.35, 0.2, 0.12)];
pub const COSTADOS: [Vec3; 2] = [Vec3::new(-0.47, 0.26, -0.04), Vec3::new(0.47, 0.26, -0.04)];
const CENTRO: Vec3 = Vec3::new(0.0, 0.22, 0.0);
const NUCLEO_CERRADO: Vec3 = Vec3::new(0.0, 0.383, -0.278);
const SALIDA_DEL_NUCLEO: f32 = 0.1;
const MITAD_DEL_NUCLEO: f32 = 0.045;
const FIN_DE_LA_ESPALDA: f32 = -0.4;
const CAJAS: [(Vec3, Vec3); 4] = [
    (Vec3::new(-0.24, 0.05, -0.1), Vec3::new(0.24, 0.46, 0.14)),
    (Vec3::new(-0.24, 0.05, -0.48), Vec3::new(0.24, 0.39, -0.1)),
    (Vec3::new(-0.35, 0.0, 0.14), Vec3::new(0.35, 0.27, 0.5)),
    (Vec3::new(-0.5, 0.15, -0.22), Vec3::new(0.5, 0.33, 0.02)),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona {
    Nucleo,
    Espalda,
    Blindaje,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Postura {
    pub lugar: Vec3,
    pub giro: Quat,
}

impl Postura {
    pub fn mirando_a(lugar: Vec3, rumbo: Vec3, alabeo: f32) -> Self {
        let rumbo = rumbo.normalize_or(Vec3::Z);
        let giro = Quat::from_rotation_y(rumbo.x.atan2(rumbo.z))
            * Quat::from_rotation_x(-rumbo.y.clamp(-1.0, 1.0).asin())
            * Quat::from_rotation_z(alabeo);
        Self { lugar, giro }
    }

    pub fn forma(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(TAMANIO), self.giro, self.lugar)
            * Mat4::from_translation(-CENTRO)
    }

    pub fn al_mundo(&self, local: Vec3) -> Vec3 {
        self.lugar + self.giro * ((local - CENTRO) * TAMANIO)
    }

    pub fn nucleo(&self, apertura: f32) -> Vec3 {
        self.al_mundo(asiento_del_nucleo(apertura) - Vec3::Y * MITAD_DEL_NUCLEO)
    }

    pub fn zona_que_toca(&self, punto: Vec3, radio: f32, nucleo: Option<f32>) -> Option<Zona> {
        if let Some(apertura) = nucleo
            && self.nucleo(apertura).distance(punto) <= RADIO_DEL_NUCLEO + radio
        {
            return Some(Zona::Nucleo);
        }
        let es_la_espalda = self.al_modelo(punto).z < FIN_DE_LA_ESPALDA;
        self.toca(punto, radio).then_some(if es_la_espalda {
            Zona::Espalda
        } else {
            Zona::Blindaje
        })
    }

    pub fn toca(&self, punto: Vec3, radio: f32) -> bool {
        let local = self.al_modelo(punto);
        let alcance = radio / TAMANIO;
        CAJAS.iter().any(|(minimo, maximo)| {
            local.clamp(*minimo, *maximo).distance_squared(local) <= alcance * alcance
        })
    }

    fn al_modelo(&self, punto: Vec3) -> Vec3 {
        self.giro.inverse() * (punto - self.lugar) / TAMANIO + CENTRO
    }
}

pub fn asiento_del_nucleo(apertura: f32) -> Vec3 {
    NUCLEO_CERRADO + Vec3::Y * SALIDA_DEL_NUCLEO * apertura
}
