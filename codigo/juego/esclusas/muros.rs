use std::f32::consts::PI;

use glam::{Mat4, Vec3};

pub const LARGO_DEL_MURO: f32 = 60.0;
pub const DISTANCIA_DEL_MURO: f32 = 48.0;
const FONDO_VISIBLE: f32 = -640.0;
const LIMITE_TRASERO: f32 = 40.0;

pub fn muros_a_la_vista(boca: f32, fondo: f32) -> impl Iterator<Item = Mat4> {
    let desde = boca.min(LIMITE_TRASERO + (boca - LIMITE_TRASERO).rem_euclid(LARGO_DEL_MURO));
    let hasta = fondo.max(FONDO_VISIBLE);
    let cuantos = ((desde - hasta) / LARGO_DEL_MURO).ceil().max(0.0) as usize;
    (0..cuantos).flat_map(move |tramo| {
        let lejania = desde - (tramo as f32 + 0.5) * LARGO_DEL_MURO;
        [(-1.0, 0.0), (1.0, PI)].map(|(lado, giro)| {
            Mat4::from_translation(Vec3::new(lado * DISTANCIA_DEL_MURO, 0.0, lejania))
                * Mat4::from_rotation_y(giro)
        })
    })
}

#[cfg(test)]
mod pruebas {
    use super::muros_a_la_vista;

    #[test]
    fn los_muros_van_en_parejas_y_no_pasan_de_la_boca_ni_del_fondo() {
        for boca in [-500.0, -90.0, 24.0, 3_000.0] {
            let muros: Vec<_> = muros_a_la_vista(boca, -2_000.0).collect();
            assert!(muros.len().is_multiple_of(2) && muros.len() < 26);
            for muro in &muros {
                assert!(muro.w_axis.z < boca);
            }
        }
        assert_eq!(muros_a_la_vista(9_000.0, 100.0).count(), 0);
        assert_eq!(muros_a_la_vista(-900.0, -4_000.0).count(), 0);
    }

    #[test]
    fn al_avanzar_los_muros_no_dan_saltos() {
        let lejania = |boca: f32| {
            muros_a_la_vista(boca, -9_000.0)
                .map(|muro| muro.w_axis.z)
                .fold(f32::MIN, f32::max)
        };
        let antes = lejania(500.0);
        let despues = lejania(501.0);
        assert!((despues - antes - 1.0).abs() < 0.01);
    }
}
