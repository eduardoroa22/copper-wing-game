use glam::Vec3;

use super::fijacion::seguir;
use crate::juego::amenazas::Blanco;
use crate::juego::arena::Traslado;
use crate::utilidades::girar_hacia;

const RAPIDEZ: f32 = 170.0;
const GIRO_POR_SEGUNDO: f32 = 7.0;
const VIDA: f32 = 2.2;
const ESPOLETA: f32 = 2.5;

#[derive(Clone, Copy, Debug)]
pub struct TiroCargado {
    pub lugar: Vec3,
    pub velocidad: Vec3,
    pub blanco: Option<Vec3>,
    vida: f32,
}

#[derive(Default)]
pub struct TirosCargados {
    lista: Vec<TiroCargado>,
}

impl TirosCargados {
    pub fn lanzar(&mut self, lugar: Vec3, rumbo: Vec3, blanco: Option<Vec3>) {
        self.lista.push(TiroCargado {
            lugar,
            velocidad: rumbo.normalize_or(Vec3::NEG_Z) * RAPIDEZ,
            blanco,
            vida: VIDA,
        });
    }

    pub fn actualizar(&mut self, blancos: &[Blanco], delta: f32) {
        for tiro in &mut self.lista {
            tiro.blanco = tiro
                .blanco
                .and_then(|previo| seguir(previo, blancos, delta))
                .map(|blanco| blanco.centro);
            if let Some(destino) = tiro.blanco {
                tiro.velocidad = girar_hacia(
                    tiro.velocidad,
                    destino - tiro.lugar,
                    GIRO_POR_SEGUNDO * delta,
                ) * RAPIDEZ;
            }
            tiro.lugar += tiro.velocidad * delta;
            tiro.vida -= delta;
        }
    }

    pub fn reventar(&mut self, blancos: &[Blanco]) -> Vec<Vec3> {
        let mut estallidos = Vec::new();
        self.lista.retain(|tiro| {
            let toca = blancos
                .iter()
                .any(|blanco| blanco.centro.distance(tiro.lugar) <= blanco.radio + ESPOLETA);
            let revienta = toca || tiro.vida <= 0.0;
            if revienta {
                estallidos.push(tiro.lugar);
            }
            !revienta
        });
        estallidos
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for tiro in &mut self.lista {
            tiro.lugar = traslado.solidario(tiro.lugar);
            tiro.velocidad = traslado.girar(tiro.velocidad);
            tiro.blanco = tiro.blanco.map(|blanco| traslado.solidario(blanco));
        }
    }

    pub fn tiros(&self) -> impl Iterator<Item = &TiroCargado> + '_ {
        self.lista.iter()
    }
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::TirosCargados;
    use crate::juego::amenazas::Blanco;

    #[test]
    fn persigue_a_su_blanco_aunque_se_mueva_y_revienta_al_alcanzarlo() {
        let mut blanco = Blanco {
            centro: Vec3::new(25.0, 8.0, -120.0),
            velocidad: Vec3::new(-6.0, 0.0, 70.0),
            radio: 1.5,
        };
        let mut tiros = TirosCargados::default();
        tiros.lanzar(Vec3::ZERO, Vec3::NEG_Z, Some(blanco.centro));
        let delta = 1.0 / 60.0;
        let mut estallidos = Vec::new();
        for _ in 0..120 {
            blanco.centro += blanco.velocidad * delta;
            tiros.actualizar(&[blanco], delta);
            estallidos = tiros.reventar(&[blanco]);
            if !estallidos.is_empty() {
                break;
            }
        }
        assert_eq!(estallidos.len(), 1);
        assert!(estallidos[0].distance(blanco.centro) < 5.0);
    }

    #[test]
    fn sin_blanco_sigue_recto_y_revienta_al_agotarse() {
        let mut tiros = TirosCargados::default();
        tiros.lanzar(Vec3::ZERO, Vec3::NEG_Z, None);
        let mut estallidos = Vec::new();
        for _ in 0..200 {
            tiros.actualizar(&[], 1.0 / 60.0);
            estallidos.extend(tiros.reventar(&[]));
        }
        assert_eq!(estallidos.len(), 1);
        assert!(estallidos[0].x.abs() < 1e-3 && estallidos[0].z < -300.0);
    }
}
