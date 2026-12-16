use glam::{Quat, Vec3};

use super::marco::Marco;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::trampa::{Trampa, atrapa};

const ALCANCE_LEJANO: f32 = 230.0;
const ALCANCE_CERCANO: f32 = 38.0;
const CONO_DE_VISTA: f32 = 0.45;

pub struct Presa<'a> {
    pub marco: &'a Marco,
    pub lugar: Vec3,
    pub velocidad: Vec3,
    pub trampa: Option<Trampa>,
    pub disparos: &'a mut Proyectiles,
    pub hay_tregua: bool,
    pub hace_sacacorchos: bool,
}

impl Presa<'_> {
    pub fn esta_atrapado(&self, lugar: Vec3) -> bool {
        atrapa(self.trampa, self.marco.a_la_nave(lugar))
    }

    pub fn ve(&self, lugar: Vec3) -> bool {
        let hacia = lugar - self.lugar;
        let distancia = hacia.length();
        let delante = self.marco.rumbo().dot(hacia) > distancia * CONO_DE_VISTA;
        delante && (ALCANCE_CERCANO..ALCANCE_LEJANO).contains(&distancia) && !self.hay_tregua
    }

    pub fn encuentro_desde(&self, origen: Vec3, rapidez: f32) -> Vec3 {
        let vuelo = tiempo_de_encuentro(self.lugar - origen, self.velocidad, rapidez);
        self.lugar + self.velocidad * vuelo
    }

    pub fn tirar_desde(&mut self, origen: Vec3, rapidez: f32) {
        let hacia = self.encuentro_desde(origen, rapidez) - origen;
        self.tirar_hacia(origen, hacia, rapidez);
    }

    pub fn tirar_en_abanico(&mut self, origen: Vec3, cuantos: usize, abertura: f32, rapidez: f32) {
        let hacia = self.encuentro_desde(origen, rapidez) - origen;
        for indice in 0..cuantos {
            let parte = indice as f32 / (cuantos.max(2) - 1) as f32 - 0.5;
            let giro = Quat::from_rotation_y(parte * abertura);
            self.tirar_hacia(origen, giro * hacia, rapidez);
        }
    }

    pub fn tirar_hacia(&mut self, origen: Vec3, hacia: Vec3, rapidez: f32) {
        let velocidad = hacia.normalize_or(Vec3::Z) * rapidez;
        self.disparos.lanzar(
            self.marco.a_la_nave(origen),
            self.marco.girar_a_la_nave(velocidad),
        );
    }
}

fn tiempo_de_encuentro(hacia: Vec3, velocidad: Vec3, rapidez: f32) -> f32 {
    let a = rapidez * rapidez - velocidad.length_squared();
    let b = hacia.dot(velocidad);
    let c = hacia.length_squared();
    if a <= 0.0 {
        return c.sqrt() / rapidez;
    }
    (b + (b * b + a * c).sqrt()) / a
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::tiempo_de_encuentro;

    #[test]
    fn el_tiro_se_adelanta_a_una_nave_que_cruza() {
        let nave = Vec3::new(0.0, 0.0, -100.0);
        let velocidad = Vec3::X * 50.0;
        let vuelo = tiempo_de_encuentro(nave, velocidad, 115.0);
        let alcanzado = (nave + velocidad * vuelo).length();
        assert!((alcanzado - 115.0 * vuelo).abs() < 0.01);
    }
}
