use glam::Vec3;

use super::arena::Traslado;
use super::persecucion::FONDO_VISIBLE;
use crate::motor::Resplandor;

pub const FOGONAZOS_POR_SEGUNDO: usize = 3;
const VENTANA: f32 = 1.0;
const DURACION: f32 = 0.11;
const PARTE_DEL_ESTALLIDO: f32 = 0.6;
const RADIO_MAXIMO: f32 = 9.0;
const HALO: [f32; 4] = [1.0, 0.96, 0.86, 0.35];
const NUCLEO: [f32; 3] = [1.0, 1.0, 1.0];
const TAMANIO_DEL_NUCLEO: f32 = 0.42;

struct Fogonazo {
    lugar: Vec3,
    radio: f32,
    edad: f32,
}

#[derive(Default)]
pub struct Fogonazos {
    recientes: Vec<Fogonazo>,
}

impl Fogonazos {
    pub fn encender(&mut self, lugar: Vec3, radio_del_estallido: f32) -> bool {
        if self.recientes.len() >= FOGONAZOS_POR_SEGUNDO {
            return false;
        }
        self.recientes.push(Fogonazo {
            lugar,
            radio: (radio_del_estallido * PARTE_DEL_ESTALLIDO).min(RADIO_MAXIMO),
            edad: 0.0,
        });
        true
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for fogonazo in &mut self.recientes {
            fogonazo.lugar = traslado.solidario(fogonazo.lugar);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for fogonazo in &mut self.recientes {
            fogonazo.lugar.z += velocidad_de_avance * delta;
            fogonazo.edad += delta;
        }
        self.recientes.retain(|fogonazo| fogonazo.edad < VENTANA);
    }

    pub fn resplandores(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.recientes
            .iter()
            .filter(|fogonazo| fogonazo.edad < DURACION && fogonazo.lugar.z <= FONDO_VISIBLE)
            .map(|fogonazo| {
                let restante = 1.0 - fogonazo.edad / DURACION;
                Resplandor::redondo(fogonazo.lugar, fogonazo.radio, HALO)
                    .con_nucleo(NUCLEO, TAMANIO_DEL_NUCLEO)
                    .atenuado(restante)
            })
    }
}

#[cfg(test)]
mod pruebas {
    use super::{FOGONAZOS_POR_SEGUNDO, Fogonazos};
    use glam::Vec3;

    const CUADRO: f32 = 1.0 / 60.0;

    #[test]
    fn nunca_hay_mas_de_tres_fogonazos_en_un_segundo() {
        let mut fogonazos = Fogonazos::default();
        let mut encendidos: Vec<usize> = Vec::new();
        for cuadro in 0..600 {
            if fogonazos.encender(Vec3::NEG_Z * 60.0, 7.0) {
                encendidos.push(cuadro);
            }
            fogonazos.actualizar(0.0, CUADRO);
        }
        assert!(encendidos.len() > 20);
        for grupo in encendidos.windows(FOGONAZOS_POR_SEGUNDO + 1) {
            assert!(grupo[FOGONAZOS_POR_SEGUNDO] - grupo[0] >= 59);
        }
    }

    #[test]
    fn el_fogonazo_es_blanco_y_dura_un_instante() {
        let mut fogonazos = Fogonazos::default();
        assert!(fogonazos.encender(Vec3::NEG_Z * 60.0, 7.0));
        assert_eq!(fogonazos.resplandores().count(), 1);
        fogonazos.actualizar(0.0, 0.2);
        assert_eq!(fogonazos.resplandores().count(), 0);
    }
}
