use glam::Vec3;

use super::arena::Traslado;

const DURACION: f32 = 1.6;
const SUBIDA: f32 = 4.0;
const ARRASTRE: f32 = 0.35;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RotuloDeCosecha {
    pub lugar: Vec3,
    pub cantidad: u32,
    pub edad: f32,
}

impl RotuloDeCosecha {
    pub fn opacidad(&self) -> f32 {
        (1.0 - self.edad / DURACION).clamp(0.0, 1.0).sqrt()
    }

    pub fn crecida(&self) -> f32 {
        (self.edad / 0.18).min(1.0)
    }
}

#[derive(Default)]
pub struct RotulosDeCosecha {
    lista: Vec<RotuloDeCosecha>,
}

impl RotulosDeCosecha {
    pub fn anunciar(&mut self, lugar: Vec3, cantidad: u32) {
        self.lista.push(RotuloDeCosecha {
            lugar,
            cantidad,
            edad: 0.0,
        });
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for rotulo in &mut self.lista {
            rotulo.lugar = traslado.solidario(rotulo.lugar);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for rotulo in &mut self.lista {
            rotulo.edad += delta;
            rotulo.lugar += Vec3::new(0.0, SUBIDA, velocidad_de_avance * ARRASTRE) * delta;
        }
        self.lista.retain(|rotulo| rotulo.edad < DURACION);
    }

    pub fn rotulos(&self) -> impl Iterator<Item = &RotuloDeCosecha> + '_ {
        self.lista.iter()
    }
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::RotulosDeCosecha;

    #[test]
    fn el_rotulo_sube_se_apaga_y_desaparece() {
        let mut rotulos = RotulosDeCosecha::default();
        rotulos.anunciar(Vec3::NEG_Z * 80.0, 3);
        rotulos.actualizar(70.0, 0.5);
        let rotulo = *rotulos.rotulos().next().expect("sigue en pantalla");
        assert!(rotulo.lugar.y > 1.0 && rotulo.opacidad() < 1.0);
        rotulos.actualizar(70.0, 2.0);
        assert_eq!(rotulos.rotulos().count(), 0);
    }
}
