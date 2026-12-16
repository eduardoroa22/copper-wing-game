use glam::{Vec2, Vec3};

use crate::motor::Resplandor;
use crate::utilidades::avance_entre;

const DURACION: f32 = 3.4;
const SUBIDA: f32 = 0.35;
const BAJADA: f32 = 0.8;
const ALTURA: f32 = 46.0;
const RADIO: f32 = 7.5;
const FONDO_AL_CRUZAR: f32 = 5.0;
const TRAMOS: usize = 9;
const HEBRAS: usize = 3;
const COLOR: [f32; 4] = [0.46, 0.6, 0.6, 0.36];
const PASO_DE_LA_BUSQUEDA: f32 = 6.0;

pub struct Chorro {
    pie: Vec3,
    edad: f32,
    ya_refresco: bool,
}

impl Chorro {
    pub fn en(pie: Vec3) -> Self {
        Self {
            pie,
            edad: 0.0,
            ya_refresco: false,
        }
    }

    pub fn actualizar(&mut self, nivel: f32, avance: f32, delta: f32) {
        self.pie.y = nivel;
        self.pie.z += avance * delta;
        self.edad += delta;
    }

    pub fn se_agoto(&self) -> bool {
        self.edad >= DURACION
    }

    fn altura(&self) -> f32 {
        let sube = avance_entre(self.edad, 0.0, SUBIDA);
        let baja = 1.0 - avance_entre(self.edad, DURACION - BAJADA, DURACION);
        ALTURA * sube * baja
    }

    pub fn puntos_que_golpea(&self) -> Vec<(Vec3, f32)> {
        let cuantos = (self.altura() / PASO_DE_LA_BUSQUEDA) as usize;
        (0..cuantos)
            .map(|paso| {
                let altura = PASO_DE_LA_BUSQUEDA * paso as f32;
                (self.pie + Vec3::Y * altura, RADIO)
            })
            .collect()
    }

    pub fn moja_a(&mut self, nave: Vec2) -> bool {
        let dentro = !self.ya_refresco
            && self.pie.z.abs() <= FONDO_AL_CRUZAR
            && (nave.x - self.pie.x).abs() <= RADIO
            && nave.y <= self.pie.y + self.altura();
        self.ya_refresco |= dentro;
        dentro
    }

    pub fn brillos(&self) -> Vec<Resplandor> {
        let altura = self.altura();
        (0..TRAMOS * HEBRAS)
            .map(|indice| {
                let hebra = (indice % HEBRAS) as f32 - 1.0;
                let puesto = (indice / HEBRAS) as f32 / TRAMOS as f32;
                let subida = (puesto + self.edad * 1.6).fract();
                let abanico = 1.2 + 3.6 * subida * subida;
                let vaiven = (self.edad * 9.0 + indice as f32 * 2.1).sin() * 0.5;
                let desvio = Vec3::new(hebra * abanico + vaiven, subida * altura, hebra * 0.6);
                Resplandor::redondo(self.pie + desvio, 1.5 + 2.1 * subida, COLOR)
                    .alargado(Vec3::Y * (4.2 - 2.0 * subida))
                    .atenuado(1.0 - 0.55 * subida)
            })
            .collect()
    }
}
