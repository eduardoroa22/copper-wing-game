use glam::{Mat4, Quat, Vec3};

use super::arena::Traslado;
use super::persecucion::FONDO_VISIBLE;
use crate::utilidades::Azar;

const CHISPAS_MAXIMAS: usize = 400;
const GRAVEDAD: f32 = 18.0;
const DURACION_MINIMA: f32 = 0.35;
const DURACION_MAXIMA: f32 = 0.9;
const TAMANIO_MINIMO: f32 = 0.15;
const TAMANIO_MAXIMO: f32 = 0.5;
const ARRASTRE_DEL_AVANCE: f32 = 0.6;
const RITMO_DE_GIRO: f32 = 9.0;

struct Chispa {
    posicion: Vec3,
    velocidad: Vec3,
    vida: f32,
    duracion: f32,
    tamanio: f32,
}

pub struct Chispas {
    lista: Vec<Chispa>,
    azar: Azar,
    densidad: f32,
}

impl Chispas {
    pub fn nuevas(semilla: u32) -> Self {
        Self {
            lista: Vec::new(),
            azar: Azar::nuevo(semilla),
            densidad: 1.0,
        }
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = densidad.clamp(0.0, 1.0);
        let maximo = self.maximo();
        self.lista.truncate(maximo);
    }

    fn maximo(&self) -> usize {
        (CHISPAS_MAXIMAS as f32 * self.densidad).round() as usize
    }

    pub fn estallar(&mut self, lugar: Vec3, cantidad: usize, fuerza: f32) {
        let libres = self.maximo().saturating_sub(self.lista.len());
        let cantidad = (cantidad as f32 * self.densidad).ceil() as usize;
        for _ in 0..cantidad.min(libres) {
            let rumbo = Vec3::new(
                self.azar.entre(-1.0, 1.0),
                self.azar.entre(-1.0, 1.0),
                self.azar.entre(-1.0, 1.0),
            );
            let velocidad = rumbo.normalize_or(Vec3::Y) * self.azar.entre(0.3, 1.0) * fuerza;
            let duracion = self.azar.entre(DURACION_MINIMA, DURACION_MAXIMA);
            let tamanio = self.azar.entre(TAMANIO_MINIMO, TAMANIO_MAXIMO);
            self.soltar(lugar, velocidad, duracion, tamanio);
        }
    }

    pub fn soltar(&mut self, lugar: Vec3, velocidad: Vec3, duracion: f32, tamanio: f32) {
        if self.lista.len() >= self.maximo() {
            return;
        }
        self.lista.push(Chispa {
            posicion: lugar,
            velocidad,
            vida: duracion,
            duracion,
            tamanio,
        });
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for chispa in &mut self.lista {
            chispa.posicion = traslado.solidario(chispa.posicion);
            chispa.velocidad = traslado.girar(chispa.velocidad);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        let arrastre = Vec3::Z * velocidad_de_avance * ARRASTRE_DEL_AVANCE;
        for chispa in &mut self.lista {
            chispa.velocidad.y -= GRAVEDAD * delta;
            chispa.posicion += (chispa.velocidad + arrastre) * delta;
            chispa.vida -= delta;
        }
        self.lista
            .retain(|chispa| chispa.vida > 0.0 && chispa.posicion.z <= FONDO_VISIBLE);
    }

    pub fn puntos(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.lista
            .iter()
            .map(|chispa| (chispa.posicion, chispa.tamanio_actual()))
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lista.iter().map(|chispa| {
            let tamanio = chispa.tamanio_actual();
            let giro = Quat::from_rotation_z(chispa.vida * RITMO_DE_GIRO)
                * Quat::from_rotation_x(chispa.vida * RITMO_DE_GIRO);
            Mat4::from_scale_rotation_translation(Vec3::splat(tamanio), giro, chispa.posicion)
        })
    }
}

impl Chispa {
    fn tamanio_actual(&self) -> f32 {
        self.tamanio * self.vida / self.duracion
    }
}

#[cfg(test)]
mod pruebas {
    use super::{CHISPAS_MAXIMAS, Chispas, DURACION_MAXIMA};
    use glam::Vec3;

    #[test]
    fn las_chispas_se_apagan_solas() {
        let mut chispas = Chispas::nuevas(1);
        chispas.estallar(Vec3::ZERO, 20, 10.0);
        assert_eq!(chispas.transformaciones().count(), 20);
        chispas.actualizar(0.0, DURACION_MAXIMA + 0.1);
        assert_eq!(chispas.transformaciones().count(), 0);
    }

    #[test]
    fn las_chispas_que_vuelan_hacia_la_camara_se_retiran() {
        let mut chispas = Chispas::nuevas(1);
        chispas.soltar(Vec3::ZERO, Vec3::Z * 40.0, 5.0, 0.3);
        chispas.actualizar(0.0, 0.05);
        assert_eq!(chispas.puntos().count(), 1);
        chispas.actualizar(0.0, 0.1);
        assert_eq!(chispas.puntos().count(), 0);
    }

    #[test]
    fn nunca_hay_mas_chispas_que_el_maximo() {
        let mut chispas = Chispas::nuevas(1);
        chispas.estallar(Vec3::ZERO, CHISPAS_MAXIMAS * 2, 10.0);
        assert_eq!(chispas.transformaciones().count(), CHISPAS_MAXIMAS);
    }

    #[test]
    fn con_menos_densidad_salen_menos_chispas() {
        let mut chispas = Chispas::nuevas(1);
        chispas.ajustar_densidad(0.5);
        chispas.estallar(Vec3::ZERO, 20, 10.0);
        assert_eq!(chispas.transformaciones().count(), 10);
        chispas.estallar(Vec3::ZERO, CHISPAS_MAXIMAS * 2, 10.0);
        assert_eq!(chispas.transformaciones().count(), CHISPAS_MAXIMAS / 2);
    }
}
