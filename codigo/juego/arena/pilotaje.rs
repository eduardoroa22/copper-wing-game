use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::marco::{Marco, Traslado};
use super::vuelta_en_u::VueltaEnU;
use crate::utilidades::{avance_entre, factor_de_suavizado};

pub const INICIO_DEL_VIRAJE: f32 = 260.0;
pub const RADIO_DEL_CERCO: f32 = 340.0;
pub const ALTURA_MINIMA: f32 = -13.0;
pub const ALTURA_MAXIMA: f32 = 70.0;
const DURACION_DEL_FRENADO: f32 = 1.5;
const AVANCE_EN_LIBERTAD: f32 = 0.7;
const GIRO_POR_SEGUNDO: f32 = 78.0 * PI / 180.0;
const GIRO_DEL_CERCO: f32 = 100.0 * PI / 180.0;
const GIRO_AL_ALINEARSE: f32 = 85.0 * PI / 180.0;
const GIRO_AL_ROZAR: f32 = 150.0 * PI / 180.0;
const CABECEO_MAXIMO: f32 = 36.0 * PI / 180.0;
const CABECEO_AL_ALINEARSE: f32 = 18.0 * PI / 180.0;
const RAPIDEZ_DEL_GIRO: f32 = 5.0;
const RAPIDEZ_DEL_CABECEO: f32 = 2.6;
const RITMO_DEL_RECENTRADO: f32 = 4.0;
const MARGEN_DE_ALTURA: f32 = 18.0;
const MANDO_EN_LA_VUELTA: f32 = 0.2;
const RITMO_DE_ENDEREZADO: f32 = 1.8;
const ERROR_ADMITIDO: f32 = 0.03;
const ALTURA_ADMITIDA: f32 = 6.0;
const DISTANCIA_PARA_NIVELAR: f32 = 90.0;
const ALABEO_POR_GIRO: f32 = 0.38;
const ALABEO_MAXIMO: f32 = 0.95;
const RAPIDEZ_DEL_ALABEO: f32 = 7.0;
const RETARDO_DE_LA_CAMARA: Vec2 = Vec2::new(0.11, 0.16);
const REZAGO_MAXIMO: Vec2 = Vec2::new(0.42, 0.16);
const RAPIDEZ_DEL_REZAGO: f32 = 5.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gobierno {
    Recto,
    Libre,
    Alinear,
}

pub struct Orden {
    pub direccion: Vec2,
    pub velocidad: f32,
    pub posicion: Vec2,
    pub delta: f32,
}

pub struct Pilotaje {
    marco: Marco,
    gobierno: Gobierno,
    libertad: f32,
    giro: f32,
    rezago: Vec2,
    alabeo: f32,
    vuelta: Option<VueltaEnU>,
    cerco: f32,
    sentido_del_cerco: f32,
    centro: Vec3,
    radio: f32,
}

impl Pilotaje {
    pub fn desde(lugar: Vec3) -> Self {
        Self {
            marco: Marco {
                lugar,
                ..Marco::default()
            },
            gobierno: Gobierno::Recto,
            libertad: 0.0,
            giro: 0.0,
            rezago: Vec2::ZERO,
            alabeo: 0.0,
            vuelta: None,
            cerco: 0.0,
            sentido_del_cerco: 1.0,
            centro: Vec3::ZERO,
            radio: RADIO_DEL_CERCO,
        }
    }

    pub fn acotar(&mut self, centro: Vec3, radio: f32) {
        self.centro = centro;
        self.radio = radio;
    }

    pub fn radio_del_cerco(&self) -> f32 {
        self.radio
    }

    pub fn centro_del_cerco(&self) -> Vec3 {
        self.centro
    }

    pub fn gobernar(&mut self, gobierno: Gobierno) {
        self.gobierno = gobierno;
        self.vuelta = None;
    }

    pub fn avanzar(&mut self, orden: &Orden) -> Traslado {
        let antes = self.marco;
        let delta = orden.delta;
        self.ajustar_la_libertad(delta);
        let (giro_deseado, cabeceo_deseado) = match self.gobierno {
            Gobierno::Recto => self.mantener_el_rumbo(),
            Gobierno::Libre => self.obedecer(orden.direccion),
            Gobierno::Alinear => self.alinearse(),
        };
        self.giro += (giro_deseado - self.giro) * factor_de_suavizado(RAPIDEZ_DEL_GIRO, delta);
        let mut paso = self.giro * delta;
        if let Some(vuelta) = &mut self.vuelta {
            paso += vuelta.avanzar(delta);
        }
        if self.vuelta.is_some_and(|vuelta| vuelta.termino()) {
            self.vuelta = None;
        }
        let cabeceo_previo = self.marco.cabeceo;
        self.marco.guiniada = envolver(self.marco.guiniada + paso);
        self.marco.cabeceo += (cabeceo_deseado - self.marco.cabeceo)
            * factor_de_suavizado(RAPIDEZ_DEL_CABECEO, delta);
        let recentrado =
            orden.posicion * (RITMO_DEL_RECENTRADO * self.libertad * delta).clamp(0.0, 1.0);
        self.marco.lugar += self.marco.rumbo() * orden.velocidad * delta
            + self.marco.giro() * recentrado.extend(0.0);
        self.nivelar_la_altura(delta);
        self.medir_el_movimiento(paso, self.marco.cabeceo - cabeceo_previo, delta);
        self.marco.traslado_desde(&antes, recentrado)
    }

    pub fn apartar(&mut self, empuje: Vec3, delta: f32) {
        self.marco.lugar += empuje;
        let normal = empuje.normalize_or(Vec3::Y);
        if normal.y > 0.5 {
            self.marco.cabeceo = self.marco.cabeceo.max(0.0);
            return;
        }
        let rumbo = self.marco.rumbo().with_y(0.0).normalize_or(Vec3::NEG_Z);
        let contra = -rumbo.dot(normal);
        if contra <= 0.0 {
            return;
        }
        let a_lo_largo = (rumbo + normal * contra).normalize_or(normal.cross(Vec3::Y));
        let paso = GIRO_AL_ROZAR * delta;
        let error = self.error_hacia(a_lo_largo).clamp(-paso, paso);
        self.marco.guiniada = envolver(self.marco.guiniada + error);
    }

    pub fn dar_la_vuelta(&mut self, sentido: f32) -> bool {
        let puede = self.gobierno == Gobierno::Libre && self.vuelta.is_none();
        if puede {
            let sentido = if sentido.abs() > 0.1 {
                sentido
            } else {
                -self.error_hacia(self.centro - self.marco.lugar)
            };
            self.vuelta = Some(VueltaEnU::hacia(sentido));
        }
        puede
    }

    #[cfg(test)]
    pub fn esta_dando_la_vuelta(&self) -> bool {
        self.vuelta.is_some()
    }

    pub fn marco(&self) -> &Marco {
        &self.marco
    }

    pub fn libertad(&self) -> f32 {
        self.libertad
    }

    pub fn fuerza_del_cerco(&self) -> f32 {
        self.cerco
    }

    pub fn rezago(&self) -> Vec2 {
        self.rezago
    }

    pub fn alabeo(&self) -> f32 {
        self.alabeo
    }

    pub fn factor_de_avance(&self) -> f32 {
        let vuelta = self
            .vuelta
            .map_or(1.0, |vuelta| vuelta.factor_de_velocidad());
        (1.0 + (AVANCE_EN_LIBERTAD - 1.0) * self.libertad) * vuelta
    }

    pub fn esta_alineado(&self) -> bool {
        self.marco.guiniada.abs() < ERROR_ADMITIDO && self.marco.lugar.y.abs() < ALTURA_ADMITIDA
    }

    fn ajustar_la_libertad(&mut self, delta: f32) {
        let meta = if self.gobierno == Gobierno::Recto {
            0.0
        } else {
            1.0
        };
        let paso = delta / DURACION_DEL_FRENADO;
        self.libertad += (meta - self.libertad).clamp(-paso, paso);
    }

    fn mantener_el_rumbo(&mut self) -> (f32, f32) {
        self.cerco = 0.0;
        (-self.marco.guiniada * RITMO_DE_ENDEREZADO, 0.0)
    }

    fn alinearse(&mut self) -> (f32, f32) {
        self.cerco = 0.0;
        let giro = (-self.marco.guiniada * RITMO_DE_ENDEREZADO)
            .clamp(-GIRO_AL_ALINEARSE, GIRO_AL_ALINEARSE);
        let cabeceo = (-self.marco.lugar.y / DISTANCIA_PARA_NIVELAR)
            .atan()
            .clamp(-CABECEO_AL_ALINEARSE, CABECEO_AL_ALINEARSE);
        (giro, cabeceo)
    }

    fn obedecer(&mut self, direccion: Vec2) -> (f32, f32) {
        let mando = if self.vuelta.is_some() {
            direccion * MANDO_EN_LA_VUELTA
        } else {
            direccion
        } * self.libertad;
        let propio = -mando.x * GIRO_POR_SEGUNDO;
        self.cerco = self.medir_el_cerco();
        let giro = propio + (self.giro_hacia_el_centro() - propio) * self.cerco;
        let altura = self.marco.lugar.y;
        let margen = if mando.y > 0.0 {
            (ALTURA_MAXIMA - altura) / MARGEN_DE_ALTURA
        } else {
            (altura - ALTURA_MINIMA) / MARGEN_DE_ALTURA
        };
        (giro, mando.y * CABECEO_MAXIMO * margen.clamp(0.0, 1.0))
    }

    fn medir_el_cerco(&self) -> f32 {
        if self.vuelta.is_some() {
            return 0.0;
        }
        let distancia = (self.marco.lugar - self.centro).with_y(0.0).length();
        let lejania = avance_entre(
            distancia,
            self.radio * INICIO_DEL_VIRAJE / RADIO_DEL_CERCO,
            self.radio,
        );
        let error = self.error_hacia(self.centro - self.marco.lugar).abs();
        lejania * avance_entre(error, PI * 0.2, PI * 0.45)
    }

    fn giro_hacia_el_centro(&mut self) -> f32 {
        let error = self.error_hacia(self.centro - self.marco.lugar);
        if self.cerco <= 0.0 {
            self.sentido_del_cerco = if error < 0.0 { -1.0 } else { 1.0 };
        }
        if error.abs() < PI * 0.75 {
            self.sentido_del_cerco = error.signum();
        }
        self.sentido_del_cerco * GIRO_DEL_CERCO
    }

    fn error_hacia(&self, direccion: Vec3) -> f32 {
        envolver((-direccion.x).atan2(-direccion.z) - self.marco.guiniada)
    }

    fn nivelar_la_altura(&mut self, delta: f32) {
        let altura = &mut self.marco.lugar.y;
        if self.gobierno == Gobierno::Recto {
            *altura -= *altura * factor_de_suavizado(1.0, delta);
        }
        *altura = altura.clamp(ALTURA_MINIMA, ALTURA_MAXIMA);
    }

    fn medir_el_movimiento(&mut self, paso: f32, subida: f32, delta: f32) {
        if delta <= 0.0 {
            return;
        }
        let ritmo = Vec2::new(paso, subida) / delta;
        let atraso = (-ritmo * RETARDO_DE_LA_CAMARA).clamp(-REZAGO_MAXIMO, REZAGO_MAXIMO);
        self.rezago += (atraso - self.rezago) * factor_de_suavizado(RAPIDEZ_DEL_REZAGO, delta);
        let deseado = (ritmo.x * ALABEO_POR_GIRO).clamp(-ALABEO_MAXIMO, ALABEO_MAXIMO);
        self.alabeo += (deseado - self.alabeo) * factor_de_suavizado(RAPIDEZ_DEL_ALABEO, delta);
    }
}

fn envolver(angulo: f32) -> f32 {
    (angulo + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
#[path = "pruebas_del_pilotaje.rs"]
mod pruebas;
