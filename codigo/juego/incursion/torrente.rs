use glam::{EulerRot, Mat4, Quat, Vec2, Vec3};

use crate::motor::Resplandor;
use crate::utilidades::Azar;

pub const PIEZAS_MAXIMAS: usize = 84;
pub const FOGONAZOS_MAXIMOS: usize = 6;
const PIEZAS_POR_SEGUNDO: f32 = 62.0;
const PARTE_DE_SEMILLAS: f32 = 0.62;
const NACIMIENTO_CERCANO: f32 = -6.0;
const NACIMIENTO_LEJANO: f32 = 10.0;
const HUECO_CENTRAL: Vec2 = Vec2::new(12.0, 8.0);
const ZONA_DE_NACIMIENTO: Vec2 = Vec2::new(29.0, 19.0);
const RAPIDEZ_MINIMA: f32 = 150.0;
const RAPIDEZ_MAXIMA: f32 = 230.0;
const FONDO_DEL_TORRENTE: f32 = -250.0;
const CONVERGENCIA: f32 = 0.0016;
const TAMANIO_DE_SEMILLA: f32 = 1.7;
const TAMANIO_DE_CHATARRA: Vec2 = Vec2::new(0.9, 2.8);
const GIRO_MAXIMO: f32 = 7.0;
const FOGONAZOS_POR_SEGUNDO: f32 = 1.6;
const DURACION_DEL_FOGONAZO: f32 = 0.55;
const RAPIDEZ_DEL_FOGONAZO: f32 = 120.0;
const RADIO_DEL_FOGONAZO: Vec2 = Vec2::new(7.0, 13.0);
const COLOR_DEL_FOGONAZO: [f32; 4] = [1.6, 0.62, 0.16, 0.5];
const NUCLEO_DEL_FOGONAZO: [f32; 3] = [1.0, 0.9, 0.6];
const RADIO_DEL_BRILLO_DE_SEMILLA: f32 = 1.6;
const COLOR_DEL_BRILLO_DE_SEMILLA: [f32; 4] = [0.9, 0.55, 0.08, 0.0];
const SEMILLA_DEL_AZAR: u32 = 9187;

struct Pieza {
    lugar: Vec3,
    velocidad: Vec3,
    giro: f32,
    rapidez_de_giro: f32,
    tamanio: Vec3,
    es_semilla: bool,
}

struct Fogonazo {
    lugar: Vec3,
    radio: f32,
    edad: f32,
}

pub struct Torrente {
    piezas: Vec<Pieza>,
    fogonazos: Vec<Fogonazo>,
    azar: Azar,
    pendientes: f32,
    fogonazos_pendientes: f32,
}

impl Default for Torrente {
    fn default() -> Self {
        Self {
            piezas: Vec::with_capacity(PIEZAS_MAXIMAS),
            fogonazos: Vec::with_capacity(FOGONAZOS_MAXIMOS),
            azar: Azar::nuevo(SEMILLA_DEL_AZAR),
            pendientes: 0.0,
            fogonazos_pendientes: 0.0,
        }
    }
}

impl Torrente {
    pub fn vaciar(&mut self) {
        self.piezas.clear();
        self.fogonazos.clear();
        self.pendientes = 0.0;
        self.fogonazos_pendientes = 0.0;
    }

    pub fn actualizar(&mut self, caudal: f32, densidad: f32, delta: f32) {
        let tope = ((PIEZAS_MAXIMAS as f32 * densidad).round() as usize).min(PIEZAS_MAXIMAS);
        self.pendientes += PIEZAS_POR_SEGUNDO * caudal * densidad * delta;
        while self.pendientes >= 1.0 {
            self.pendientes -= 1.0;
            if self.piezas.len() < tope {
                let pieza = self.nueva_pieza();
                self.piezas.push(pieza);
            }
        }
        self.fogonazos_pendientes += FOGONAZOS_POR_SEGUNDO * caudal * delta;
        while self.fogonazos_pendientes >= 1.0 {
            self.fogonazos_pendientes -= 1.0;
            if self.fogonazos.len() < FOGONAZOS_MAXIMOS {
                let fogonazo = self.nuevo_fogonazo();
                self.fogonazos.push(fogonazo);
            }
        }
        for pieza in &mut self.piezas {
            pieza.lugar += pieza.velocidad * delta;
            pieza.giro += pieza.rapidez_de_giro * delta;
        }
        for fogonazo in &mut self.fogonazos {
            fogonazo.lugar.z -= RAPIDEZ_DEL_FOGONAZO * delta;
            fogonazo.edad += delta;
        }
        self.piezas
            .retain(|pieza| pieza.lugar.z > FONDO_DEL_TORRENTE);
        self.fogonazos
            .retain(|fogonazo| fogonazo.edad < DURACION_DEL_FOGONAZO);
    }

    pub fn transformaciones(&self, semillas: bool) -> impl Iterator<Item = Mat4> + '_ {
        self.piezas
            .iter()
            .filter(move |pieza| pieza.es_semilla == semillas)
            .map(|pieza| {
                Mat4::from_scale_rotation_translation(
                    pieza.tamanio,
                    Quat::from_euler(EulerRot::XYZ, pieza.giro, pieza.giro * 0.6, 0.0),
                    pieza.lugar,
                )
            })
    }

    #[cfg(test)]
    pub fn velocidades(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.piezas.iter().map(|pieza| pieza.velocidad)
    }

    pub fn brillos(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let semillas = self
            .piezas
            .iter()
            .filter(|pieza| pieza.es_semilla)
            .map(|pieza| {
                Resplandor::redondo(
                    pieza.lugar,
                    RADIO_DEL_BRILLO_DE_SEMILLA,
                    COLOR_DEL_BRILLO_DE_SEMILLA,
                )
            });
        let fogonazos = self.fogonazos.iter().map(|fogonazo| {
            let vida = 1.0 - fogonazo.edad / DURACION_DEL_FOGONAZO;
            Resplandor::redondo(fogonazo.lugar, fogonazo.radio, COLOR_DEL_FOGONAZO)
                .con_nucleo(NUCLEO_DEL_FOGONAZO, 0.3)
                .atenuado(vida * vida)
        });
        semillas.chain(fogonazos)
    }

    fn nueva_pieza(&mut self) -> Pieza {
        let borde = self.lugar_perimetral();
        let lugar = borde.extend(self.azar.entre(NACIMIENTO_CERCANO, NACIMIENTO_LEJANO));
        let rapidez = self.azar.entre(RAPIDEZ_MINIMA, RAPIDEZ_MAXIMA);
        let es_semilla = self.azar.fraccion() < PARTE_DE_SEMILLAS;
        let tamanio = if es_semilla {
            Vec3::splat(TAMANIO_DE_SEMILLA)
        } else {
            let ancho = self
                .azar
                .entre(TAMANIO_DE_CHATARRA.x, TAMANIO_DE_CHATARRA.y);
            Vec3::new(ancho, ancho * 0.3, ancho * 0.8)
        };
        let hacia_el_centro = -borde * CONVERGENCIA;
        Pieza {
            lugar,
            velocidad: Vec3::new(hacia_el_centro.x, hacia_el_centro.y, -1.0).normalize() * rapidez,
            giro: self.azar.entre(0.0, std::f32::consts::TAU),
            rapidez_de_giro: self.azar.entre(-GIRO_MAXIMO, GIRO_MAXIMO),
            tamanio,
            es_semilla,
        }
    }

    fn nuevo_fogonazo(&mut self) -> Fogonazo {
        let borde = self.lugar_perimetral();
        Fogonazo {
            lugar: borde.extend(self.azar.entre(-90.0, -30.0)),
            radio: self.azar.entre(RADIO_DEL_FOGONAZO.x, RADIO_DEL_FOGONAZO.y),
            edad: 0.0,
        }
    }

    fn lugar_perimetral(&mut self) -> Vec2 {
        loop {
            let lugar = Vec2::new(
                self.azar.entre(-ZONA_DE_NACIMIENTO.x, ZONA_DE_NACIMIENTO.x),
                self.azar.entre(-ZONA_DE_NACIMIENTO.y, ZONA_DE_NACIMIENTO.y),
            );
            if lugar.x.abs() > HUECO_CENTRAL.x || lugar.y.abs() > HUECO_CENTRAL.y {
                return lugar;
            }
        }
    }
}
