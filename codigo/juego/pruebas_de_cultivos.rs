use super::{Cultivos, Siembra, VIDA_DEL_ESPANTAPAJAROS};
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use glam::Vec2;

fn avanzar(cultivos: &mut Cultivos, disparos: &mut Proyectiles, segundos: f32, armados: bool) {
    for _ in 0..(segundos * 60.0) as u32 {
        let siembra = Siembra {
            velocidad_de_avance: 70.0,
            hay_siembra: true,
            estan_armados: armados,
            objetivo: Vec2::new(0.0, -20.0),
            disparos: &mut *disparos,
            trampa: None,
        };
        cultivos.actualizar(1.0 / 60.0, siembra);
    }
}

#[test]
fn las_terrazas_traen_espantapajaros_que_solo_disparan_armados() {
    let mut cultivos = Cultivos::nuevos();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    avanzar(&mut cultivos, &mut disparos, 12.0, false);
    assert!(cultivos.terrazas.len() > 5);
    assert!(cultivos.cabezas().count() > 0);
    assert_eq!(disparos.transformaciones().count(), 0);
    avanzar(&mut cultivos, &mut disparos, 8.0, true);
    assert!(disparos.transformaciones().count() > 0);
}

#[test]
fn un_espantapajaros_cae_tras_varios_disparos_y_se_puede_rozar() {
    let mut cultivos = Cultivos::nuevos();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    avanzar(&mut cultivos, &mut disparos, 12.0, false);
    let cabeza = cultivos.cabezas().next().unwrap_or_default();
    assert!(cultivos.choca_con(cabeza, 1.0).is_some());
    let mut ultimo = None;
    for _ in 0..VIDA_DEL_ESPANTAPAJAROS {
        ultimo = cultivos
            .recibir_disparo(cabeza, 0.5)
            .map(|baja| baja.suceso);
    }
    assert_eq!(ultimo, Some(Suceso::EspantapajarosDerribado));
    assert!(cultivos.cabezas().all(|otra| otra != cabeza));
}

#[test]
fn limpiar_tres_terrazas_seguidas_da_premio_y_dejar_pasar_una_corta_la_racha() {
    let mut cultivos = Cultivos::nuevos();
    let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
    let mut premios = 0;
    let mut derribados = 0;
    while derribados < 3 {
        avanzar(&mut cultivos, &mut disparos, 0.5, false);
        let Some(cabeza) = cultivos.cabezas().next() else {
            continue;
        };
        for _ in 0..VIDA_DEL_ESPANTAPAJAROS {
            cultivos.recibir_disparo(cabeza, 0.5);
        }
        derribados += 1;
        premios += u32::from(cultivos.tomar_el_premio());
    }
    assert_eq!(premios, 1);
    avanzar(&mut cultivos, &mut disparos, 20.0, false);
    assert_eq!(cultivos.racha, 0);
}
