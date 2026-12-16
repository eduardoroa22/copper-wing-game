use glam::{Vec2, Vec3};

use super::NIVEL_DEL_AGUA;
use crate::motor::Resplandor;
use crate::utilidades::{Azar, avance_entre};

const GOTAS_MAXIMAS: usize = 700;
const MANCHAS_MAXIMAS: usize = 120;
const GRAVEDAD: f32 = 24.0;
const GOTAS_POR_SEGUNDO: f32 = 900.0;
const MANCHAS_POR_SEGUNDO: f32 = 46.0;
const SEPARACION_DE_LAS_ALAS: f32 = 2.1;
const ARRASTRE_DE_LAS_GOTAS: f32 = 0.55;
const VIDA_DE_UNA_MANCHA: f32 = 0.95;
const ALTURA_DE_LA_MANCHA: f32 = 0.06;
const LIMITE_TRASERO: f32 = 8.0;
const INICIO_DEL_DESVANECIDO: f32 = 2.5;
const COLOR_DE_LA_GOTA: [f32; 3] = [0.86, 0.96, 0.95];
const COLOR_DE_LA_MANCHA: [f32; 3] = [0.8, 0.92, 0.9];
const SEMILLA: u32 = 5150;

struct Gota {
    lugar: Vec3,
    velocidad: Vec3,
    vida: f32,
    duracion: f32,
    radio: f32,
}

struct Mancha {
    lugar: Vec3,
    deriva: f32,
    edad: f32,
}

pub struct Espuma {
    gotas: Vec<Gota>,
    manchas: Vec<Mancha>,
    azar: Azar,
    densidad: f32,
    nivel: f32,
    gotas_pendientes: f32,
    manchas_pendientes: f32,
}

impl Default for Espuma {
    fn default() -> Self {
        Self {
            gotas: Vec::new(),
            manchas: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            densidad: 1.0,
            nivel: NIVEL_DEL_AGUA,
            gotas_pendientes: 0.0,
            manchas_pendientes: 0.0,
        }
    }
}

impl Espuma {
    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = densidad.clamp(0.1, 1.0);
    }

    pub fn levantar(&mut self, nave: Vec2, cercania: f32, delta: f32) {
        if cercania <= 0.0 {
            return;
        }
        self.gotas_pendientes += GOTAS_POR_SEGUNDO * cercania * self.densidad * delta;
        self.manchas_pendientes += MANCHAS_POR_SEGUNDO * self.densidad.max(0.5) * delta;
        while self.gotas_pendientes >= 1.0 {
            self.gotas_pendientes -= 1.0;
            let lado = self.lado();
            let origen = Vec3::new(
                nave.x + lado * (SEPARACION_DE_LAS_ALAS + self.azar.entre(-0.4, 0.4)),
                self.nivel,
                self.azar.entre(-1.0, 2.0),
            );
            let velocidad = Vec3::new(
                lado * self.azar.entre(3.5, 8.0),
                self.azar.entre(4.0, 13.0) * (0.5 + 0.5 * cercania),
                self.azar.entre(-6.0, 4.0),
            );
            self.soltar(origen, velocidad);
        }
        while self.manchas_pendientes >= 1.0 {
            self.manchas_pendientes -= 1.0;
            let lado = self.lado();
            if self.manchas.len() < MANCHAS_MAXIMAS {
                let x = nave.x + lado * SEPARACION_DE_LAS_ALAS;
                self.manchas.push(Mancha {
                    lugar: Vec3::new(x, self.nivel + ALTURA_DE_LA_MANCHA, 1.0),
                    deriva: lado * self.azar.entre(2.0, 4.5),
                    edad: 0.0,
                });
            }
        }
    }

    pub fn salpicar(&mut self, lugar: Vec3, gotas: usize) {
        let cantidad = (gotas as f32 * self.densidad).ceil() as usize;
        for _ in 0..cantidad {
            let velocidad = Vec3::new(
                self.azar.entre(-7.0, 7.0),
                self.azar.entre(7.0, 17.0),
                self.azar.entre(-7.0, 5.0),
            );
            self.soltar(lugar, velocidad);
        }
    }

    pub fn actualizar(&mut self, nivel: f32, velocidad_de_avance: f32, delta: f32) {
        self.nivel = nivel;
        let arrastre = Vec3::Z * velocidad_de_avance * ARRASTRE_DE_LAS_GOTAS;
        for gota in &mut self.gotas {
            gota.velocidad.y -= GRAVEDAD * delta;
            gota.lugar += (gota.velocidad + arrastre) * delta;
            gota.vida -= delta;
        }
        self.gotas.retain(|gota| {
            gota.vida > 0.0 && gota.lugar.z < LIMITE_TRASERO && gota.lugar.y >= nivel - 0.1
        });
        for mancha in &mut self.manchas {
            mancha.lugar.z += velocidad_de_avance * delta;
            mancha.lugar.x += mancha.deriva * delta;
            mancha.edad += delta;
        }
        self.manchas
            .retain(|mancha| mancha.edad < VIDA_DE_UNA_MANCHA && mancha.lugar.z < LIMITE_TRASERO);
    }

    pub fn brillos(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let gotas = self.gotas.iter().map(|gota| {
            let fuerza = (gota.vida / gota.duracion).min(1.0) * cercania_de(gota.lugar.z) * 0.42;
            Resplandor::redondo(gota.lugar, gota.radio, tintar(COLOR_DE_LA_GOTA, fuerza))
                .alargado(gota.velocidad * 0.006)
        });
        let manchas = self.manchas.iter().map(|mancha| {
            let avance = mancha.edad / VIDA_DE_UNA_MANCHA;
            let color = tintar(
                COLOR_DE_LA_MANCHA,
                0.2 * (1.0 - avance) * cercania_de(mancha.lugar.z),
            );
            Resplandor::redondo(mancha.lugar, 0.35 + 1.1 * avance, color)
                .alargado(Vec3::Z * 2.4)
                .en_el_suelo()
        });
        manchas.chain(gotas)
    }

    #[cfg(test)]
    pub fn cantidad_de_gotas(&self) -> usize {
        self.gotas.len()
    }

    fn lado(&mut self) -> f32 {
        if self.azar.fraccion() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }

    fn soltar(&mut self, lugar: Vec3, velocidad: Vec3) {
        if self.gotas.len() >= (GOTAS_MAXIMAS as f32 * self.densidad) as usize {
            return;
        }
        let duracion = self.azar.entre(0.45, 0.95);
        let radio = self.azar.entre(0.08, 0.3);
        self.gotas.push(Gota {
            lugar,
            velocidad,
            vida: duracion,
            duracion,
            radio,
        });
    }
}

fn cercania_de(profundidad: f32) -> f32 {
    1.0 - avance_entre(profundidad, INICIO_DEL_DESVANECIDO, LIMITE_TRASERO)
}

fn tintar([rojo, verde, azul]: [f32; 3], fuerza: f32) -> [f32; 4] {
    [rojo * fuerza, verde * fuerza, azul * fuerza, fuerza]
}
