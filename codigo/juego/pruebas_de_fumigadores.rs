use super::fumigadores::{
    BORDE_DE_LA_PANTALLA, Fumigadores, INTERVALO_ENTRE_FUMIGADORES, PROFUNDIDAD_DEL_FUMIGADOR,
    VIDA_DEL_FUMIGADOR,
};
use super::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;

fn avanzar(fumigadores: &mut Fumigadores, segundos: f32, activos: bool) -> Vec<Suceso> {
    let mut sucesos = Vec::new();
    for _ in 0..(segundos / CUADRO).round() as u32 {
        fumigadores.actualizar(CUADRO, 70.0, activos, None, &mut sucesos);
    }
    sucesos
}

fn avanzar_hasta(fumigadores: &mut Fumigadores, condicion: impl Fn(f32) -> bool) -> f32 {
    let mut tiempo = 0.0;
    let mut sucesos = Vec::new();
    while tiempo < 30.0 {
        let primero = fumigadores.posiciones().next().map_or(0.0, |lugar| lugar.x);
        if condicion(primero) {
            break;
        }
        fumigadores.actualizar(CUADRO, 70.0, false, None, &mut sucesos);
        tiempo += CUADRO;
    }
    tiempo
}

fn derribar(fumigadores: &mut Fumigadores) -> Option<Suceso> {
    let lugar = fumigadores.posiciones().next()?;
    (0..VIDA_DEL_FUMIGADOR)
        .filter_map(|_| fumigadores.recibir_disparo(lugar, 0.5))
        .map(|baja| baja.suceso)
        .last()
}

fn recien_llegado() -> (Fumigadores, f32) {
    let mut fumigadores = Fumigadores::nuevos();
    let sucesos = avanzar(&mut fumigadores, 1.6, true);
    assert_eq!(sucesos, vec![Suceso::FumigadorAvisa]);
    let sentido = fumigadores.aviso().map_or(0.0, |(sentido, _)| sentido);
    (fumigadores, sentido)
}

#[test]
fn avisa_por_el_borde_antes_de_entrar_en_pantalla() {
    let (mut fumigadores, sentido) = recien_llegado();
    assert!(sentido != 0.0);
    let lugar = fumigadores.posiciones().next().unwrap_or_default();
    assert_eq!(lugar.z, PROFUNDIDAD_DEL_FUMIGADOR);
    assert!(lugar.x * sentido < -BORDE_DE_LA_PANTALLA);
    let espera = avanzar_hasta(&mut fumigadores, |x| x.abs() <= BORDE_DE_LA_PANTALLA);
    assert!(espera > 0.9 && espera < 1.6);
    assert!(fumigadores.aviso().is_none());
    assert!(fumigadores.humo().count() <= 3);
    avanzar(&mut fumigadores, 1.0, false);
    assert!(fumigadores.humo().count() > 10);
}

#[test]
fn cruza_lento_por_la_franja_de_tiro() {
    let (mut fumigadores, _) = recien_llegado();
    avanzar_hasta(&mut fumigadores, |x| x.abs() <= 41.0);
    let cruce = avanzar_hasta(&mut fumigadores, |x| x.abs() > 41.0);
    assert!(cruce > 5.0);
}

#[test]
fn derribado_antes_del_centro_disipa_su_nube() {
    let (mut fumigadores, _) = recien_llegado();
    avanzar_hasta(&mut fumigadores, |x| x.abs() < 30.0);
    assert!(fumigadores.nubes_de(1) > 0);
    assert_eq!(
        derribar(&mut fumigadores),
        Some(Suceso::FumigadorDerribadoATiempo)
    );
    assert_eq!(fumigadores.nubes_de(1), 0);
    avanzar(&mut fumigadores, 0.7, false);
    assert_eq!(fumigadores.humo().count(), 0);
}

#[test]
fn derribado_tras_el_centro_no_da_premio() {
    let (mut fumigadores, sentido) = recien_llegado();
    avanzar_hasta(&mut fumigadores, |x| x * sentido > 5.0);
    assert_eq!(derribar(&mut fumigadores), Some(Suceso::FumigadorDerribado));
}

#[test]
fn si_escapa_lo_avisa_una_vez_y_se_va() {
    let (mut fumigadores, _) = recien_llegado();
    let sucesos = avanzar(&mut fumigadores, 16.0, false);
    let escapes = sucesos
        .iter()
        .filter(|suceso| **suceso == Suceso::FumigadorEscapa)
        .count();
    assert_eq!(escapes, 1);
    assert_eq!(fumigadores.posiciones().count(), 0);
}

#[test]
fn nunca_hay_mas_de_dos_a_la_vez() {
    let mut fumigadores = Fumigadores::nuevos();
    for _ in 0..12 {
        avanzar(&mut fumigadores, INTERVALO_ENTRE_FUMIGADORES * 0.5, true);
        assert!(fumigadores.posiciones().count() <= 2);
    }
}

#[test]
fn apagados_no_llegan_nuevos() {
    let mut fumigadores = Fumigadores::nuevos();
    avanzar(&mut fumigadores, 10.0, false);
    assert_eq!(fumigadores.posiciones().count(), 0);
}
