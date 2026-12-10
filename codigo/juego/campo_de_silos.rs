use glam::{Mat4, Quat, Vec3};

use crate::utilidades::Azar;

const CANTIDAD_DE_SILOS: usize = 48;
const LARGO_DEL_CAMPO: f32 = 420.0;
const LIMITE_TRASERO: f32 = 20.0;
const DISTANCIA_LIBRE: f32 = 11.0;
const DISTANCIA_LATERAL_MAXIMA: f32 = 60.0;
const ALTURA_MINIMA: f32 = -22.0;
const ALTURA_MAXIMA: f32 = 24.0;
const TAMANIO_MINIMO: f32 = 5.0;
const TAMANIO_MAXIMO: f32 = 13.0;
const GIRO_MAXIMO: f32 = 0.35;
const INCLINACION_MAXIMA: f32 = 0.45;
const SEMILLA: u32 = 2026;

struct Silo {
    posicion: Vec3,
    tamanio: f32,
    giro: f32,
    velocidad_de_giro: f32,
    inclinacion: f32,
}

pub struct CampoDeSilos {
    silos: Vec<Silo>,
    azar: Azar,
}

impl CampoDeSilos {
    pub fn nuevo() -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let silos = (0..CANTIDAD_DE_SILOS)
            .map(|_| {
                let profundidad = LIMITE_TRASERO - azar.entre(0.0, LARGO_DEL_CAMPO);
                Silo::al_azar(&mut azar, profundidad)
            })
            .collect();
        Self { silos, azar }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for silo in &mut self.silos {
            silo.posicion.z += velocidad_de_avance * delta;
            silo.giro += silo.velocidad_de_giro * delta;
            if silo.posicion.z > LIMITE_TRASERO {
                let profundidad = silo.posicion.z - LARGO_DEL_CAMPO;
                *silo = Silo::al_azar(&mut self.azar, profundidad);
            }
        }
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.silos.iter().map(Silo::transformacion)
    }
}

impl Silo {
    fn al_azar(azar: &mut Azar, profundidad: f32) -> Self {
        let lateral = azar.signo() * azar.entre(DISTANCIA_LIBRE, DISTANCIA_LATERAL_MAXIMA);
        let altura = azar.entre(ALTURA_MINIMA, ALTURA_MAXIMA);
        Self {
            posicion: Vec3::new(lateral, altura, profundidad),
            tamanio: azar.entre(TAMANIO_MINIMO, TAMANIO_MAXIMO),
            giro: azar.entre(0.0, std::f32::consts::TAU),
            velocidad_de_giro: azar.entre(-GIRO_MAXIMO, GIRO_MAXIMO),
            inclinacion: azar.entre(-INCLINACION_MAXIMA, INCLINACION_MAXIMA),
        }
    }

    fn transformacion(&self) -> Mat4 {
        let rotacion = Quat::from_rotation_z(self.inclinacion) * Quat::from_rotation_y(self.giro);
        Mat4::from_scale_rotation_translation(Vec3::splat(self.tamanio), rotacion, self.posicion)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{CampoDeSilos, DISTANCIA_LIBRE, LIMITE_TRASERO};

    #[test]
    fn los_silos_dejan_libre_el_carril_de_la_nave() {
        let mut campo = CampoDeSilos::nuevo();
        for _ in 0..2000 {
            campo.actualizar(60.0, 1.0 / 30.0);
        }
        for silo in &campo.silos {
            assert!(silo.posicion.x.abs() >= DISTANCIA_LIBRE);
            assert!(silo.posicion.z <= LIMITE_TRASERO);
        }
    }
}
