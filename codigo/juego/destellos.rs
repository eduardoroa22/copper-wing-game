use glam::Vec3;

use super::arena::Traslado;
use super::persecucion::FONDO_VISIBLE;
use crate::motor::Resplandor;

const DESTELLOS_MAXIMOS: usize = 64;
const ARRASTRE_DEL_AVANCE: f32 = 0.6;
const DURACION_MINIMA: f32 = 0.18;
const DURACION_POR_RADIO: f32 = 0.02;
const DURACION_MAXIMA: f32 = 0.9;
const TAMANIO_INICIAL: f32 = 0.55;

struct Destello {
    lugar: Vec3,
    radio: f32,
    color: [f32; 4],
    vida: f32,
    duracion: f32,
}

#[derive(Default)]
pub struct Destellos {
    lista: Vec<Destello>,
}

impl Destellos {
    pub fn encender(&mut self, lugar: Vec3, radio: f32, color: [f32; 4]) {
        if self.lista.len() >= DESTELLOS_MAXIMOS {
            self.lista.remove(0);
        }
        let duracion = (DURACION_MINIMA + radio * DURACION_POR_RADIO).min(DURACION_MAXIMA);
        self.lista.push(Destello {
            lugar,
            radio,
            color,
            vida: duracion,
            duracion,
        });
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for destello in &mut self.lista {
            destello.lugar = traslado.solidario(destello.lugar);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        let arrastre = Vec3::Z * velocidad_de_avance * ARRASTRE_DEL_AVANCE * delta;
        for destello in &mut self.lista {
            destello.lugar += arrastre;
            destello.vida -= delta;
        }
        self.lista
            .retain(|destello| destello.vida > 0.0 && destello.lugar.z <= FONDO_VISIBLE);
    }

    pub fn resplandores(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista.iter().map(|destello| {
            let restante = destello.vida / destello.duracion;
            let crecimiento = TAMANIO_INICIAL + (1.0 - TAMANIO_INICIAL) * (1.0 - restante);
            Resplandor::redondo(destello.lugar, destello.radio * crecimiento, destello.color)
                .atenuado(restante * restante)
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DESTELLOS_MAXIMOS, DURACION_MAXIMA, Destellos};
    use glam::Vec3;

    #[test]
    fn un_destello_crece_se_apaga_y_desaparece() {
        let mut destellos = Destellos::default();
        destellos.encender(Vec3::NEG_Z * 50.0, 10.0, [1.0, 0.8, 0.4, 0.5]);
        let primero = destellos.resplandores().next().map(|brillo| brillo.radio);
        destellos.actualizar(0.0, 0.1);
        let despues = destellos.resplandores().next().map(|brillo| brillo.radio);
        assert!(despues > primero);
        destellos.actualizar(0.0, DURACION_MAXIMA);
        assert_eq!(destellos.resplandores().count(), 0);
    }

    #[test]
    fn nunca_hay_mas_destellos_que_el_maximo() {
        let mut destellos = Destellos::default();
        for _ in 0..DESTELLOS_MAXIMOS * 2 {
            destellos.encender(Vec3::ZERO, 2.0, [1.0; 4]);
        }
        assert_eq!(destellos.resplandores().count(), DESTELLOS_MAXIMOS);
    }
}
