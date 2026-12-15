use glam::Vec2;

use super::{Mando, Nivel, Sector};
use crate::juego::amenazas::Amenazas;
use crate::juego::sucesos::Suceso;
use crate::juego::transmisiones::Transmisiones;
use crate::juego::tunel::Tunel;

const CUADRO: f32 = 1.0 / 60.0;

struct Mundo {
    amenazas: Amenazas,
    transmisiones: Transmisiones,
    tunel: Tunel,
    sucesos: Vec<Suceso>,
}

impl Mundo {
    fn nuevo() -> Self {
        Self {
            amenazas: Amenazas::nuevas(),
            transmisiones: Transmisiones::default(),
            tunel: Tunel::default(),
            sucesos: Vec::new(),
        }
    }

    fn avanzar(&mut self, nivel: &mut Nivel, segundos: f32) {
        for _ in 0..(segundos / CUADRO) as u32 {
            let mando = Mando {
                amenazas: &mut self.amenazas,
                transmisiones: &mut self.transmisiones,
                tunel: &mut self.tunel,
                objetivo: Vec2::ZERO,
                sucesos: &mut self.sucesos,
            };
            nivel.actualizar(CUADRO, mando);
            self.tunel.actualizar(70.0, CUADRO);
        }
    }
}

#[test]
fn el_tutorial_retrasa_las_oleadas_y_el_campo_abierto() {
    let mut mundo = Mundo::nuevo();
    let mut con_tutorial = Nivel::nuevo(true);
    mundo.avanzar(&mut con_tutorial, 5.0);
    assert!(!con_tutorial.hay_oleadas());
    mundo.avanzar(&mut con_tutorial, 6.0);
    assert!(con_tutorial.hay_oleadas());
    mundo.avanzar(&mut con_tutorial, 50.0);
    assert_eq!(con_tutorial.sector(), Sector::Campos);
    let mut sin_tutorial = Nivel::nuevo(false);
    let mut otro_mundo = Mundo::nuevo();
    otro_mundo.avanzar(&mut sin_tutorial, 61.0);
    assert_eq!(sin_tutorial.sector(), Sector::Arena);
}

#[test]
fn el_nivel_recorre_los_tres_sectores_hasta_el_final() {
    let mut mundo = Mundo::nuevo();
    let mut nivel = Nivel::nuevo(false);
    mundo.avanzar(&mut nivel, 45.0);
    assert_eq!(nivel.sector(), Sector::Campos);
    mundo.avanzar(&mut nivel, 20.0);
    assert_eq!(nivel.sector(), Sector::Arena);
    assert!(!nivel.hay_oleadas());
    mundo.avanzar(&mut nivel, 60.0);
    assert_eq!(nivel.sector(), Sector::Arena);
    nivel.anotar(&[Suceso::JefeDerribado, Suceso::ArenaCerrada]);
    mundo.avanzar(&mut nivel, 6.0);
    assert_eq!(nivel.sector(), Sector::Silos);
    mundo.avanzar(&mut nivel, 10.0);
    assert!(nivel.factor_de_velocidad() > 1.15);
    assert!(mundo.tunel.luces().count() > 0);
    mundo.avanzar(&mut nivel, 67.0);
    assert_eq!(nivel.sector(), Sector::Cosechadora);
    assert!(!mundo.sucesos.contains(&Suceso::CosechadoraLlega));
    mundo.avanzar(&mut nivel, 12.0);
    assert!(mundo.sucesos.contains(&Suceso::CosechadoraLlega));
    assert_eq!(mundo.tunel.luces().count(), 0);
    nivel.anotar(&[Suceso::CosechadoraVencida]);
    assert!(nivel.esta_terminado());
    assert!(!nivel.hay_oleadas());
}

#[test]
fn derribar_al_jefe_no_basta_hay_que_volver_al_riel() {
    let mut mundo = Mundo::nuevo();
    let mut nivel = Nivel::desde(Sector::Arena);
    nivel.anotar(&[Suceso::JefeDerribado]);
    mundo.avanzar(&mut nivel, 30.0);
    assert_eq!(nivel.sector(), Sector::Arena);
    nivel.anotar(&[Suceso::ArenaCerrada]);
    mundo.avanzar(&mut nivel, 6.0);
    assert_eq!(nivel.sector(), Sector::Silos);
}
