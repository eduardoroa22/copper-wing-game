use glam::{Mat4, Vec2, Vec3};

use crate::utilidades::avance_entre;

const LIMITE_TRASERO: f32 = 40.0;
const FONDO_AL_GOLPEAR: f32 = 3.5;
const NACIMIENTO: f32 = 0.5;
const MARGEN_DE_LA_CRESTA: f32 = 1.5;
pub const ALTURA_DE_LA_PISADA: f32 = 11.0;
const RAPIDEZ_DE_LA_PISADA: f32 = 88.0;
const RAPIDEZ_DE_LA_GRANDE: f32 = 58.0;

#[derive(Clone, Copy)]
enum Talla {
    Metros(f32),
    Hasta(f32),
}

pub struct Ola {
    pub lejania: f32,
    talla: Talla,
    rapidez: f32,
    edad: f32,
    ya_golpeo: bool,
}

#[derive(Default)]
pub struct Olas {
    lista: Vec<Ola>,
}

impl Ola {
    pub fn cresta(&self, nivel: f32) -> f32 {
        let altura = match self.talla {
            Talla::Metros(metros) => metros,
            Talla::Hasta(techo) => (techo - nivel).max(1.0),
        };
        altura * avance_entre(self.edad, 0.0, NACIMIENTO)
    }

    pub fn forma(&self, nivel: f32) -> Mat4 {
        let cresta = self.cresta(nivel);
        Mat4::from_translation(Vec3::new(0.0, nivel, self.lejania))
            * Mat4::from_scale(Vec3::new(1.0, cresta, cresta * 0.9 + 2.0))
    }
}

impl Olas {
    pub fn levantar_una_pisada(&mut self, lejania: f32) {
        self.lista.push(Ola {
            lejania,
            talla: Talla::Metros(ALTURA_DE_LA_PISADA),
            rapidez: RAPIDEZ_DE_LA_PISADA,
            edad: 0.0,
            ya_golpeo: false,
        });
    }

    pub fn levantar_la_grande(&mut self, lejania: f32, techo: f32) {
        self.lista.push(Ola {
            lejania,
            talla: Talla::Hasta(techo),
            rapidez: RAPIDEZ_DE_LA_GRANDE,
            edad: 0.0,
            ya_golpeo: false,
        });
    }

    pub fn actualizar(&mut self, delta: f32) {
        for ola in &mut self.lista {
            ola.edad += delta;
            ola.lejania += ola.rapidez * delta;
        }
        self.lista.retain(|ola| ola.lejania <= LIMITE_TRASERO);
    }

    pub fn chocar_con(&mut self, nave: Vec2, nivel: f32) -> Option<Vec3> {
        let ola = self.lista.iter_mut().find(|ola| {
            !ola.ya_golpeo
                && ola.lejania.abs() <= FONDO_AL_GOLPEAR
                && nave.y < nivel + ola.cresta(nivel) - MARGEN_DE_LA_CRESTA
        })?;
        ola.ya_golpeo = true;
        Some(Vec3::Y)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Ola> {
        self.lista.iter()
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }
}
