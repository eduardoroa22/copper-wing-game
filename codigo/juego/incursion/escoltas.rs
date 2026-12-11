use glam::{Mat4, Vec2, Vec3};

use super::contrato::PasoDeIncursion;
use crate::juego::amenazas::Blanco;
use crate::juego::trampa::atrapa;
use crate::utilidades::{Azar, factor_de_suavizado};

const TAMANIO: f32 = 5.2;
pub const RADIO_DE_LA_ESCOLTA: f32 = 2.4;
const FRACCION_DE_LLEGADA: f32 = 0.85;
const RAPIDEZ_LATERAL: f32 = 1.6;
const AMPLITUD_DEL_VAIVEN: Vec2 = Vec2::new(4.0, 1.6);
const RITMO_DEL_VAIVEN: Vec2 = Vec2::new(1.4, 1.0);
const TIEMPO_DE_COMBATE: f32 = 8.0;
const VELOCIDAD_DE_RETIRADA: f32 = 70.0;
const FONDO_DE_RETIRADA: f32 = -320.0;
const ESPERA_DE_TIRO: (f32, f32) = (2.4, 3.8);
const VELOCIDAD_DEL_TIRO: f32 = 95.0;
const ALCANCE_DE_TIRO: f32 = -170.0;

struct Escolta {
    ancla: Vec3,
    puesto: Vec2,
    fase: f32,
    tiempo_en_combate: f32,
    espera_de_tiro: f32,
}

pub struct Escuadrilla {
    lista: Vec<Escolta>,
    azar: Azar,
    profundidad_de_combate: f32,
}

impl Escuadrilla {
    pub fn nueva(semilla: u32, profundidad_de_combate: f32) -> Self {
        Self {
            lista: Vec::with_capacity(8),
            azar: Azar::nuevo(semilla),
            profundidad_de_combate,
        }
    }

    pub fn lanzar(&mut self, salida: Vec3, puesto: Vec2) {
        let espera_de_tiro = self.azar.entre(ESPERA_DE_TIRO.0, ESPERA_DE_TIRO.1);
        let fase = self.azar.entre(0.0, 6.0);
        self.lista.push(Escolta {
            ancla: salida,
            puesto,
            fase,
            tiempo_en_combate: 0.0,
            espera_de_tiro,
        });
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        let delta = paso.delta;
        let blanco = paso.posicion_de_nave.extend(0.0);
        let suavizado = factor_de_suavizado(RAPIDEZ_LATERAL, delta);
        for escolta in &mut self.lista {
            if atrapa(paso.trampa, escolta.posicion()) {
                continue;
            }
            let lateral = escolta.ancla.truncate().lerp(escolta.puesto, suavizado);
            escolta.ancla = lateral.extend(escolta.ancla.z);
            if escolta.tiempo_en_combate >= TIEMPO_DE_COMBATE {
                escolta.ancla.z -= VELOCIDAD_DE_RETIRADA * delta;
                escolta.ancla.y += VELOCIDAD_DE_RETIRADA * 0.2 * delta;
                continue;
            }
            if escolta.ancla.z < self.profundidad_de_combate {
                let llegada = paso.velocidad_de_avance * FRACCION_DE_LLEGADA * delta;
                escolta.ancla.z = (escolta.ancla.z + llegada).min(self.profundidad_de_combate);
            } else {
                escolta.tiempo_en_combate += delta;
            }
            escolta.espera_de_tiro -= delta;
            if escolta.espera_de_tiro <= 0.0 && escolta.ancla.z > ALCANCE_DE_TIRO {
                escolta.espera_de_tiro = self.azar.entre(ESPERA_DE_TIRO.0, ESPERA_DE_TIRO.1);
                let origen = escolta.posicion();
                let rumbo = (blanco - origen).normalize_or(Vec3::Z);
                paso.disparos.lanzar(origen, rumbo * VELOCIDAD_DEL_TIRO);
            }
        }
        self.lista
            .retain(|escolta| escolta.ancla.z > FONDO_DE_RETIRADA);
    }

    pub fn derribar_en(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let alcance = RADIO_DE_LA_ESCOLTA + radio;
        let indice = self
            .lista
            .iter()
            .position(|escolta| escolta.posicion().distance_squared(punto) <= alcance * alcance)?;
        Some(self.lista.swap_remove(indice).posicion())
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }

    pub fn cantidad(&self) -> usize {
        self.lista.len()
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.lista.iter().map(|escolta| Blanco {
            centro: escolta.posicion(),
            velocidad: Vec3::ZERO,
            radio: RADIO_DE_LA_ESCOLTA,
        })
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lista.iter().map(|escolta| {
            let alabeo = (escolta.tiempo_en_combate * RITMO_DEL_VAIVEN.x + escolta.fase).cos();
            Mat4::from_translation(escolta.posicion())
                * Mat4::from_rotation_z(-alabeo * 0.5)
                * Mat4::from_scale(Vec3::splat(TAMANIO))
        })
    }
}

impl Escolta {
    fn posicion(&self) -> Vec3 {
        let angulo =
            Vec2::splat(self.tiempo_en_combate) * RITMO_DEL_VAIVEN + Vec2::splat(self.fase);
        let vaiven = Vec2::new(angulo.x.sin(), angulo.y.cos()) * AMPLITUD_DEL_VAIVEN;
        self.ancla + vaiven.extend(0.0)
    }
}
