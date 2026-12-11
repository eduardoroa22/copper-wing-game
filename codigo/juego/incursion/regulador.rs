use glam::{Mat4, Quat, Vec3};

pub const TAMANIO_DEL_REGULADOR: f32 = 18.0;
pub const RADIO_DEL_REGULADOR: f32 = 6.0;
pub const VIDA_DEL_REGULADOR: u32 = 20;
pub const CARGA_DEL_TIRO: f32 = 0.9;
pub const ESPERA_ENTRE_TIROS: f32 = 3.5;
pub const VELOCIDAD_DEL_TIRO: f32 = 95.0;
const FRENTE_DEL_ROMBO: f32 = 0.42;
const ALTURA_DEL_VIDRIO: f32 = 0.02;
const INCLINACION_ROTO: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
pub struct Regulador {
    pub lugar: Vec3,
    vida: u32,
    espera: f32,
    carga: f32,
    destello: f32,
    tiempo_roto: f32,
}

impl Regulador {
    pub fn nuevo(lugar: Vec3, primera_espera: f32) -> Self {
        Self {
            lugar,
            vida: VIDA_DEL_REGULADOR,
            espera: primera_espera,
            carga: 0.0,
            destello: 0.0,
            tiempo_roto: 0.0,
        }
    }

    pub fn esta_roto(&self) -> bool {
        self.vida == 0
    }

    pub fn vida(&self) -> u32 {
        self.vida
    }

    pub fn carga(&self) -> f32 {
        self.carga / CARGA_DEL_TIRO
    }

    pub fn destello(&self) -> f32 {
        self.destello
    }

    pub fn tiempo_roto(&self) -> f32 {
        self.tiempo_roto
    }

    pub fn nucleo(&self) -> Vec3 {
        self.lugar + Vec3::Y * ALTURA_DEL_VIDRIO * TAMANIO_DEL_REGULADOR
    }

    pub fn boca(&self) -> Vec3 {
        self.nucleo() + Vec3::Z * FRENTE_DEL_ROMBO * TAMANIO_DEL_REGULADOR
    }

    pub fn actualizar(&mut self, delta: f32) -> bool {
        self.destello = (self.destello - delta * 5.0).max(0.0);
        if self.esta_roto() {
            self.tiempo_roto += delta;
            return false;
        }
        if self.espera > 0.0 {
            self.espera -= delta;
            return false;
        }
        self.carga += delta;
        if self.carga < CARGA_DEL_TIRO {
            return false;
        }
        self.carga = 0.0;
        self.espera = ESPERA_ENTRE_TIROS - CARGA_DEL_TIRO;
        true
    }

    pub fn recibir(&mut self, punto: Vec3, radio: f32) -> Option<bool> {
        let alcance = RADIO_DEL_REGULADOR + radio;
        if self.esta_roto() || self.nucleo().distance_squared(punto) > alcance * alcance {
            return None;
        }
        self.vida -= 1;
        self.destello = 1.0;
        Some(self.esta_roto())
    }

    pub fn forma(&self) -> Mat4 {
        let sentido = if self.lugar.x >= 0.0 { -1.0 } else { 1.0 };
        let inclinacion = if self.esta_roto() {
            INCLINACION_ROTO * sentido
        } else {
            0.0
        };
        let hundido = if self.esta_roto() { 0.12 } else { 0.0 };
        Mat4::from_scale_rotation_translation(
            Vec3::splat(TAMANIO_DEL_REGULADOR),
            Quat::from_rotation_z(inclinacion),
            self.lugar - Vec3::Y * hundido * TAMANIO_DEL_REGULADOR,
        )
    }

    pub fn rombo(&self) -> Mat4 {
        let lado = TAMANIO_DEL_REGULADOR * 0.13;
        Mat4::from_scale_rotation_translation(
            Vec3::new(lado, lado, lado * 0.3),
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            self.boca(),
        )
    }
}
