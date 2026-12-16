use glam::{Mat4, Quat, Vec3};

use crate::juego::arena::Traslado;
use crate::juego::persecucion::FONDO_VISIBLE;
use crate::motor::Resplandor;

const PARTICULAS_MAXIMAS: usize = 900;
const ARRASTRE_DEL_AVANCE: f32 = 0.6;
const GRAVEDAD: f32 = 22.0;
const FLOTACION: f32 = 3.2;
const FRENO_DEL_FUEGO: f32 = 4.2;
const FRENO_DEL_HUMO: f32 = 2.4;
const FRENO_DE_LA_BRASA: f32 = 0.9;
const LARGO_DE_LA_BRASA: f32 = 0.032;
const LEJOS_DE_LA_CAMARA: f32 = 45.0;
const COBERTURA_DEL_HUMO: f32 = 0.42;
const COLOR_DEL_HUMO: [f32; 3] = [0.17, 0.14, 0.13];
const COLOR_DEL_REFLEJO: [f32; 3] = [0.85, 0.36, 0.1];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase {
    Fuego,
    Humo,
    Brasa,
    Metralla,
    Gota,
}

pub struct Particula {
    pub clase: Clase,
    pub lugar: Vec3,
    pub velocidad: Vec3,
    pub edad: f32,
    pub vida: f32,
    pub desde: f32,
    pub hasta: f32,
    pub giro: f32,
    pub tinte: [f32; 3],
    pub brillo: f32,
}

impl Particula {
    fn avance(&self) -> f32 {
        (self.edad / self.vida).clamp(0.0, 1.0)
    }

    fn tamanio(&self) -> f32 {
        let avance = self.avance();
        let abierto = 1.0 - (1.0 - avance) * (1.0 - avance);
        self.desde + (self.hasta - self.desde) * abierto
    }

    fn mover(&mut self, arrastre: Vec3, delta: f32) {
        let (freno, caida) = match self.clase {
            Clase::Fuego => (FRENO_DEL_FUEGO, -FLOTACION),
            Clase::Humo => (FRENO_DEL_HUMO, -FLOTACION),
            Clase::Brasa => (FRENO_DE_LA_BRASA, GRAVEDAD * 0.7),
            Clase::Metralla | Clase::Gota => (0.3, GRAVEDAD),
        };
        self.velocidad *= (-freno * delta).exp();
        self.velocidad.y -= caida * delta;
        self.lugar += (self.velocidad + arrastre) * delta;
        self.edad += delta;
    }

    fn resplandor(&self) -> Option<Resplandor> {
        let avance = self.avance();
        let resto = 1.0 - avance;
        let radio = self.tamanio();
        match self.clase {
            Clase::Fuego => {
                let [rojo, verde, azul] = color_del_fuego(avance, self.tinte);
                let cerca = ((FONDO_VISIBLE - self.lugar.z) / LEJOS_DE_LA_CAMARA).clamp(0.15, 1.0);
                let fuerza = resto.powf(1.3) * 0.62 * self.brillo * cerca;
                Some(
                    Resplandor::redondo(
                        self.lugar,
                        radio,
                        [rojo * fuerza, verde * fuerza, azul * fuerza, 0.26 * resto],
                    )
                    .con_nucleo([1.0, 0.93, 0.74], 0.2 * resto * resto * self.brillo),
                )
            }
            Clase::Humo => {
                let entrada = (avance * 6.0).min(1.0);
                let cobertura = COBERTURA_DEL_HUMO * entrada * resto.powf(1.2);
                let calor = (1.0 - avance * 3.5).max(0.0) * 0.5;
                let color = std::array::from_fn::<f32, 3, _>(|canal| {
                    (COLOR_DEL_HUMO[canal] + COLOR_DEL_REFLEJO[canal] * calor) * cobertura
                });
                Some(Resplandor::redondo(
                    self.lugar,
                    radio,
                    [color[0], color[1], color[2], cobertura],
                ))
            }
            Clase::Brasa | Clase::Gota => {
                let [rojo, verde, azul] = self.tinte;
                let cerca = ((FONDO_VISIBLE - self.lugar.z) / LEJOS_DE_LA_CAMARA).clamp(0.12, 1.0);
                let fuerza = resto.sqrt() * 0.95 * cerca * self.brillo.sqrt();
                Some(
                    Resplandor::redondo(
                        self.lugar,
                        radio.max(0.05) * 2.2,
                        [rojo * fuerza, verde * fuerza, azul * fuerza, 0.0],
                    )
                    .alargado(self.velocidad * LARGO_DE_LA_BRASA)
                    .con_nucleo([1.0, 0.95, 0.85], 0.25 * resto),
                )
            }
            Clase::Metralla => {
                let brillo = (1.0 - avance * 1.8).max(0.0);
                (brillo > 0.0).then(|| {
                    Resplandor::redondo(
                        self.lugar,
                        radio * 2.6,
                        [0.9 * brillo, 0.34 * brillo, 0.08 * brillo, 0.0],
                    )
                })
            }
        }
    }
}

pub struct Particulas {
    lista: Vec<Particula>,
    maximo: usize,
}

impl Default for Particulas {
    fn default() -> Self {
        Self {
            lista: Vec::new(),
            maximo: PARTICULAS_MAXIMAS,
        }
    }
}

impl Particulas {
    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.maximo = (PARTICULAS_MAXIMAS as f32 * densidad) as usize;
        self.lista.truncate(self.maximo);
    }

    pub fn soltar(&mut self, particula: Particula) {
        if self.lista.len() < self.maximo {
            self.lista.push(particula);
        }
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for particula in &mut self.lista {
            particula.lugar = traslado.fijo(particula.lugar);
            particula.velocidad = traslado.girar(particula.velocidad);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        let arrastre = Vec3::Z * velocidad_de_avance * ARRASTRE_DEL_AVANCE;
        for particula in &mut self.lista {
            particula.mover(arrastre, delta);
        }
        self.lista.retain(|particula| {
            particula.edad < particula.vida && particula.lugar.z <= FONDO_VISIBLE - 1.0
        });
    }

    pub fn resplandores(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let de = |humo: bool| {
            self.lista
                .iter()
                .filter(move |particula| (particula.clase == Clase::Humo) == humo)
                .filter_map(Particula::resplandor)
        };
        de(true).chain(de(false))
    }

    pub fn metralla(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lista
            .iter()
            .filter(|particula| particula.clase == Clase::Metralla)
            .map(|particula| {
                let angulo = particula.edad * particula.giro;
                let forma = Vec3::new(1.0, 0.35, 1.6) * particula.tamanio();
                Mat4::from_scale_rotation_translation(
                    forma,
                    Quat::from_rotation_x(angulo) * Quat::from_rotation_y(angulo * 0.7),
                    particula.lugar,
                )
            })
    }

    #[cfg(test)]
    pub fn cuantas(&self) -> usize {
        self.lista.len()
    }
}

fn color_del_fuego(avance: f32, tinte: [f32; 3]) -> [f32; 3] {
    const VIVO: [f32; 3] = [1.5, 1.2, 0.75];
    const APAGADO: [f32; 3] = [0.5, 0.09, 0.02];
    let mezclar = |desde: [f32; 3], hasta: [f32; 3], paso: f32| {
        std::array::from_fn(|canal| desde[canal] + (hasta[canal] - desde[canal]) * paso)
    };
    if avance < 0.3 {
        mezclar(VIVO, tinte, avance / 0.3)
    } else {
        mezclar(tinte, APAGADO, (avance - 0.3) / 0.7)
    }
}
