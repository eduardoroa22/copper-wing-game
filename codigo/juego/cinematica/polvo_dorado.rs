use std::f32::consts::TAU;

use glam::Vec3;

use super::guion::INICIO_DE_LA_SOMBRA;
use crate::motor::Resplandor;
use crate::utilidades::{Azar, avance_entre};

const MOTAS: usize = 90;
const SEMILLA: u32 = 5150;
const ZONA_MINIMA: Vec3 = Vec3::new(-9.0, -1.4, -7.0);
const ZONA_MAXIMA: Vec3 = Vec3::new(9.0, 4.5, 7.0);
const SUBIDA: f32 = 0.09;
const VAIVEN: f32 = 0.35;
const RADIO: (f32, f32) = (0.02, 0.055);
const COLOR: [f32; 4] = [1.0, 0.72, 0.3, 0.0];
const BRILLO_MINIMO: f32 = 0.35;

pub fn polvo_dorado(tiempo: f32) -> Vec<Resplandor> {
    let presencia =
        1.0 - avance_entre(tiempo, INICIO_DE_LA_SOMBRA - 1.0, INICIO_DE_LA_SOMBRA + 2.0);
    if presencia <= 0.0 {
        return Vec::new();
    }
    let mut azar = Azar::nuevo(SEMILLA);
    let alto = ZONA_MAXIMA.y - ZONA_MINIMA.y;
    (0..MOTAS)
        .map(|_| {
            let origen = Vec3::new(
                azar.entre(ZONA_MINIMA.x, ZONA_MAXIMA.x),
                azar.entre(0.0, alto),
                azar.entre(ZONA_MINIMA.z, ZONA_MAXIMA.z),
            );
            let (fase, ritmo) = (azar.entre(0.0, TAU), azar.entre(0.2, 0.5));
            let altura = (origen.y + tiempo * SUBIDA).rem_euclid(alto);
            let vaiven = (tiempo * ritmo + fase).sin() * VAIVEN;
            let lugar = Vec3::new(origen.x + vaiven, ZONA_MINIMA.y + altura, origen.z);
            let pulso = 0.5 + 0.5 * (tiempo * ritmo * 2.0 + fase).sin();
            let brillo = BRILLO_MINIMO + (1.0 - BRILLO_MINIMO) * pulso;
            Resplandor::redondo(lugar, azar.entre(RADIO.0, RADIO.1), COLOR)
                .atenuado(brillo * presencia)
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::{MOTAS, ZONA_MAXIMA, ZONA_MINIMA, polvo_dorado};
    use crate::juego::cinematica::guion::INICIO_DE_LA_SOMBRA;

    #[test]
    fn el_polvo_flota_al_amanecer_y_la_sombra_se_lo_lleva() {
        let motas = polvo_dorado(5.0);
        assert_eq!(motas.len(), MOTAS);
        for mota in &motas {
            assert!(mota.centro.y >= ZONA_MINIMA.y && mota.centro.y <= ZONA_MAXIMA.y);
        }
        assert!(polvo_dorado(INICIO_DE_LA_SOMBRA + 3.0).is_empty());
    }
}
