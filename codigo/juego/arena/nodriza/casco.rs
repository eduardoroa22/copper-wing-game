use glam::{Mat4, Quat, Vec3};

use crate::juego::arena::marco::Marco;
use crate::juego::cosechadora::BOCA_DEL_MODELO;
use crate::juego::incursion::DURACION_DE_SUCCION;

pub const TAMANIO: f32 = 375.0;
pub const CENTRO: Vec3 = Vec3::new(0.0, 40.0, -387.5);
pub const CENTRO_DEL_CERCO: Vec3 = Vec3::new(0.0, 0.0, 115.0);
pub const RADIO_DEL_ASEDIO: f32 = 235.0;
pub const OJOS: [Vec3; 2] = [Vec3::new(-0.07, 0.05, 0.5), Vec3::new(0.07, 0.05, 0.5)];
pub const COMPUERTAS: [Vec3; 2] = [Vec3::new(-0.15, -0.013, 0.5), Vec3::new(0.15, -0.013, 0.5)];
pub const EJES: [Vec3; 2] = [
    Vec3::new(-0.125, -0.0335, 0.5),
    Vec3::new(0.125, -0.0335, 0.5),
];
pub const EJE_DEL_TAMBOR: Vec3 = Vec3::new(0.0, -0.0335, 0.405);
pub const FRENTE_DEL_TAMBOR: Vec3 = Vec3::new(0.0, -0.0335, 0.5);
pub const ENCAJE_DEL_TAMBOR: f32 = 0.2359;
pub const RADIO_DEL_OJO: f32 = 13.0;
pub const RADIO_DE_LA_COMPUERTA: f32 = 15.0;
pub const RADIO_DEL_EJE: f32 = 14.0;
const MEDIO_CASCO: Vec3 = Vec3::new(0.172, 0.2, 0.5);
const HOLGURA_DEL_CASCO: f32 = 16.0;
const BOCA_AL_TRAGAR: Vec3 = Vec3::new(0.0, -3.7, -12.0);

pub fn al_mundo(local: Vec3) -> Vec3 {
    CENTRO + local * TAMANIO
}

pub fn toca_el_casco(punto: Vec3, radio: f32) -> bool {
    let local = (punto - CENTRO) / TAMANIO;
    let alcance = radio / TAMANIO;
    local
        .clamp(-MEDIO_CASCO, MEDIO_CASCO)
        .distance_squared(local)
        <= alcance * alcance
}

pub fn esta_dentro_del_casco(lugar: Vec3, margen: f32) -> bool {
    let local = ((lugar - CENTRO) / TAMANIO).abs();
    let holgura = margen / TAMANIO;
    local.x <= MEDIO_CASCO.x + holgura && local.z <= MEDIO_CASCO.z + holgura
}

pub fn resbalar_por_el_casco(lugar: Vec3) -> Vec3 {
    let relativo = lugar - CENTRO;
    let fuera = MEDIO_CASCO * TAMANIO + Vec3::splat(HOLGURA_DEL_CASCO);
    let hondura = Vec3::new(fuera.x - relativo.x.abs(), 0.0, fuera.z - relativo.z.abs());
    if hondura.x <= 0.0 || hondura.z <= 0.0 {
        return lugar;
    }
    if hondura.x < hondura.z {
        lugar.with_x(lugar.x + hondura.x * relativo.x.signum())
    } else {
        lugar.with_z(lugar.z + hondura.z * relativo.z.signum())
    }
}

#[derive(Clone, Copy)]
pub struct Trago {
    desde: Vec3,
    giro: Quat,
    pub tiempo: f32,
}

impl Trago {
    pub fn desde_el(marco: &Marco) -> Self {
        Self {
            desde: marco.a_la_nave(CENTRO),
            giro: marco.giro().inverse(),
            tiempo: 0.0,
        }
    }

    pub fn avance(&self) -> f32 {
        let avance = (self.tiempo / DURACION_DE_SUCCION).clamp(0.0, 1.0);
        avance * avance * (3.0 - 2.0 * avance)
    }

    fn forma(&self) -> Mat4 {
        let avance = self.avance();
        let hasta = BOCA_AL_TRAGAR - BOCA_DEL_MODELO * TAMANIO;
        Mat4::from_scale_rotation_translation(
            Vec3::splat(TAMANIO),
            self.giro.slerp(Quat::IDENTITY, avance),
            self.desde.lerp(hasta, avance),
        )
    }
}

pub fn forma_para_la_nave(marco: &Marco, trago: Option<&Trago>) -> Mat4 {
    match trago {
        Some(trago) => trago.forma(),
        None => {
            marco.vista() * Mat4::from_translation(CENTRO) * Mat4::from_scale(Vec3::splat(TAMANIO))
        }
    }
}
