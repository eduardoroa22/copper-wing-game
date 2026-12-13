use glam::Vec2;

use super::tunel::{LADOS, vertice};

const PASADAS: usize = 4;
const MARGEN: f32 = 2.6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Paredes {
    radio: Vec2,
}

impl Paredes {
    pub fn nuevas(radio: Vec2) -> Self {
        Self { radio }
    }

    pub fn contener(&self, lugar: Vec2) -> Vec2 {
        let mut contenido = lugar;
        for _ in 0..PASADAS {
            for lado in 0..LADOS {
                contenido += self.retroceso(lado, contenido);
            }
        }
        contenido
    }

    fn retroceso(&self, lado: usize, lugar: Vec2) -> Vec2 {
        let inicio = vertice(lado, self.radio);
        let fin = vertice((lado + 1) % LADOS, self.radio);
        let hacia_dentro = (fin - inicio).perp().normalize_or_zero();
        let holgura = (lugar - inicio).dot(hacia_dentro);
        hacia_dentro * (MARGEN - holgura).max(0.0)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Paredes;
    use glam::Vec2;

    const RADIO: Vec2 = Vec2::new(44.0, 30.0);

    #[test]
    fn un_lugar_de_dentro_no_se_mueve() {
        let paredes = Paredes::nuevas(RADIO);
        for lugar in [Vec2::ZERO, Vec2::new(34.0, 0.0), Vec2::new(-12.0, 20.0)] {
            assert_eq!(paredes.contener(lugar), lugar);
        }
    }

    #[test]
    fn una_esquina_de_fuera_vuelve_dentro_y_ya_no_se_mueve() {
        let paredes = Paredes::nuevas(RADIO);
        for esquina in [Vec2::new(34.0, 20.0), Vec2::new(-38.0, -24.0)] {
            let contenida = paredes.contener(esquina);
            assert!(contenida.length() < esquina.length());
            assert!(contenida.distance(paredes.contener(contenida)) < 0.05);
        }
    }
}
