use glam::Vec3;

use crate::motor::Resplandor;
use crate::utilidades::avance_entre;

const DURACION: f32 = 6.5;
const SALIDA: f32 = -14.0;
const LLEGADA: f32 = -78.0;
const HUIDA: f32 = 46.0;
const LARGO: f32 = 15.0;
const VERTEBRAS: usize = 9;
const COLOR: [f32; 4] = [0.012, 0.05, 0.055, 0.8];
const BIGOTES: [f32; 2] = [-1.0, 1.0];

pub struct Bagre {
    columna: f32,
    edad: f32,
}

impl Bagre {
    pub fn bajo(columna: f32) -> Self {
        Self { columna, edad: 0.0 }
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.edad += delta;
    }

    pub fn se_fue(&self) -> bool {
        self.edad >= DURACION
    }

    pub fn sombra(&self, nivel: f32) -> Vec<Resplandor> {
        let avance = self.edad / DURACION;
        let visible = avance_entre(avance, 0.0, 0.12) * (1.0 - avance_entre(avance, 0.82, 1.0));
        let huida = avance_entre(avance, 0.6, 1.0);
        let cabeza = Vec3::new(
            self.columna + huida * huida * HUIDA,
            nivel + 0.12,
            SALIDA + (LLEGADA - SALIDA) * avance.sqrt(),
        );
        let mut partes: Vec<_> = (0..VERTEBRAS)
            .map(|vertebra| {
                let puesto = vertebra as f32 / (VERTEBRAS - 1) as f32;
                let coletazo = (self.edad * 7.0 - puesto * 3.4).sin() * 2.2 * puesto;
                let grosor = 2.5 * (1.0 - puesto).powf(0.7) + 0.5;
                let lugar = cabeza + Vec3::new(coletazo, 0.0, puesto * LARGO);
                Resplandor::redondo(lugar, grosor, COLOR).alargado(Vec3::Z * (grosor * 0.8 + 0.7))
            })
            .collect();
        partes.extend(BIGOTES.map(|lado| {
            let lugar = cabeza + Vec3::new(lado * 2.2, 0.0, -2.4);
            Resplandor::redondo(lugar, 0.4, COLOR).alargado(Vec3::new(lado * 1.6, 0.0, -1.8))
        }));
        partes
            .into_iter()
            .map(|parte| parte.en_el_suelo().atenuado(visible))
            .collect()
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Bagre, DURACION, LARGO};

    #[test]
    fn el_bagre_pasa_por_delante_y_se_pierde() {
        let mut bagre = Bagre::bajo(3.0);
        bagre.actualizar(DURACION * 0.4);
        let sombra = bagre.sombra(-22.0);
        assert!(
            sombra
                .iter()
                .all(|parte| parte.centro.z < LARGO && parte.centro.z > -90.0)
        );
        assert!(sombra[0].color[3] > 0.7);
        bagre.actualizar(DURACION);
        assert!(bagre.se_fue());
    }
}
