mod anillos;
mod estelas;
mod humo;
#[cfg(test)]
mod pruebas;
mod tobera;

use glam::{Mat4, Vec3};

use anillos::Anillos;
use estelas::{Estelas, Puntas};
use humo::{Chimenea, Humo};
pub use tobera::{COLOR_EXTERIOR, Empuje, TOBERA_DEL_MODELO, Tobera, componer_tobera};

use crate::juego::arena::Traslado;
use crate::juego::hangar::Planta;
use crate::motor::Escena;

const FRACCION_DEL_AVANCE: f32 = 0.12;
const VELOCIDAD_DE_LA_CORRIENTE: f32 = 9.0;
const CORRIENTE_EXTRA_DEL_TURBO: f32 = 7.0;
const UMBRAL_DEL_TURBO: f32 = 0.25;
const GIRO_FUERTE: f32 = 0.6;
const MUESTRAS_MINIMAS: f32 = 4.0;
const MUESTRAS_EXTRA: f32 = 6.0;
const INTERVALO_DE_MUESTRA: f32 = 1.0 / 60.0;
const PASOS_EN_CALIDAD_BAJA: usize = 3;
const PASOS_DE_SUAVIZADO: usize = 2;

pub struct Vuelo {
    pub nave: Mat4,
    pub planta: &'static Planta,
    pub intensidad: f32,
    pub turbo: f32,
    pub giro: f32,
    pub acrobacia: bool,
}

impl Vuelo {
    fn fuerza_de_estela(&self) -> f32 {
        let giro = ((self.giro - GIRO_FUERTE) / (1.0 - GIRO_FUERTE)).clamp(0.0, 1.0);
        let acrobacia = f32::from(u8::from(self.acrobacia));
        acrobacia.max(self.turbo).max(giro)
    }
}

pub struct Propulsor {
    estelas: Estelas,
    anillos: Anillos,
    humo: Humo,
    toberas: Vec<Tobera>,
    intensidad: f32,
    turbo: f32,
    tiempo: f32,
    fase: f32,
    densidad: f32,
}

impl Default for Propulsor {
    fn default() -> Self {
        Self {
            estelas: Estelas::default(),
            anillos: Anillos::default(),
            humo: Humo::default(),
            toberas: Vec::new(),
            intensidad: 0.0,
            turbo: 0.0,
            tiempo: 0.0,
            fase: 0.0,
            densidad: 1.0,
        }
    }
}

impl Propulsor {
    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = densidad.clamp(0.1, 1.0);
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        self.estelas.trasladar(traslado);
        self.anillos.trasladar(traslado);
        self.humo.trasladar(traslado);
    }

    pub fn actualizar(&mut self, vuelo: Option<&Vuelo>, velocidad_de_avance: f32, delta: f32) {
        let retroceso = velocidad_de_avance * FRACCION_DEL_AVANCE;
        self.tiempo += delta;
        self.toberas = vuelo.map_or_else(Vec::new, |vuelo| {
            let motores = vuelo.planta.motores.iter();
            motores
                .map(|motor| Tobera::del_motor(vuelo.nave, motor))
                .collect()
        });
        let tamanio = vuelo.map_or(1.0, |vuelo| vuelo.nave.transform_vector3(Vec3::X).length());
        if let Some(vuelo) = vuelo {
            if self.turbo < UMBRAL_DEL_TURBO && vuelo.turbo >= UMBRAL_DEL_TURBO {
                self.anillos.arrancar();
                self.humo.toser();
            }
            self.turbo = vuelo.turbo;
            self.intensidad = vuelo.intensidad;
            self.fase +=
                (VELOCIDAD_DE_LA_CORRIENTE + CORRIENTE_EXTRA_DEL_TURBO * vuelo.turbo) * delta;
        }
        let puntas = vuelo.map(|vuelo| Puntas {
            lugares: vuelo
                .planta
                .puntas
                .map(|punta| vuelo.nave.transform_point3(punta)),
            fuerza: vuelo.fuerza_de_estela(),
            tamanio,
        });
        let intervalo = INTERVALO_DE_MUESTRA / self.densidad;
        self.estelas
            .actualizar(puntas.as_ref(), retroceso, intervalo, delta);
        self.anillos.actualizar(&self.toberas, retroceso, delta);
        let chimenea = vuelo.map(|vuelo| Chimenea {
            lugar: vuelo.nave.transform_point3(vuelo.planta.chimenea),
            tamanio,
            turbo: vuelo.turbo,
        });
        self.humo
            .actualizar(chimenea.as_ref(), retroceso, self.densidad, delta);
    }

    pub fn componer(&self, escena: &mut Escena) {
        let pasos = if self.densidad < 0.5 {
            PASOS_EN_CALIDAD_BAJA
        } else {
            PASOS_DE_SUAVIZADO
        };
        for cinta in self.estelas.cintas(pasos).chain(self.anillos.cintas()) {
            escena.agregar_cinta(cinta);
        }
        escena.agregar_resplandores(self.humo.resplandores());
        for tobera in &self.toberas {
            componer_tobera(escena, tobera, &self.empuje());
        }
    }

    pub fn empuje(&self) -> Empuje {
        Empuje {
            intensidad: self.intensidad,
            turbo: self.turbo,
            fase: self.fase,
            tiempo: self.tiempo,
            muestras: muestras_para(self.densidad),
        }
    }
}

pub fn muestras_para(densidad: f32) -> u32 {
    (MUESTRAS_MINIMAS + MUESTRAS_EXTRA * densidad).round() as u32
}
