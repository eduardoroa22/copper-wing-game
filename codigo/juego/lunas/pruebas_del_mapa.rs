use super::{Cuaderno, Destino, Luna, Mapa};
use crate::juego::medallas::Medalla;
use crate::juego::nivel::{Nivel, Sector};
use crate::juego::sonidos::{TEMA_DE_AGUAMANSA, TEMA_DE_LA_DRENADORA, TEMA_DE_VUELO};
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Tecla};

const CUADRO: f32 = 1.0 / 60.0;

fn pulsar(mapa: &mut Mapa, cuaderno: &Cuaderno, tecla: Tecla) -> Option<Destino> {
    let mut entrada = Entrada::default();
    entrada.pulsar(tecla);
    mapa.actualizar(&entrada, cuaderno, CUADRO)
}

fn esperar(mapa: &mut Mapa, cuaderno: &Cuaderno, segundos: f32) -> Option<Destino> {
    (0..(segundos / CUADRO) as u32)
        .find_map(|_| mapa.actualizar(&Entrada::default(), cuaderno, CUADRO))
}

#[test]
fn verdeluz_se_vuela_y_las_lunas_sin_ruta_no() {
    let cuaderno = Cuaderno::default();
    let mut mapa = Mapa::nuevo();
    assert_eq!(pulsar(&mut mapa, &cuaderno, Tecla::KeyD), None);
    assert_eq!(mapa.elegida, Luna::Vecina);
    assert_eq!(pulsar(&mut mapa, &cuaderno, Tecla::Enter), None);
    assert_eq!(pulsar(&mut mapa, &cuaderno, Tecla::KeyC), None);
    assert_eq!(esperar(&mut mapa, &cuaderno, 2.0), None);
    pulsar(&mut mapa, &cuaderno, Tecla::KeyA);
    pulsar(&mut mapa, &cuaderno, Tecla::KeyA);
    assert_eq!(mapa.elegida, Luna::Verdeluz);
    assert_eq!(pulsar(&mut mapa, &cuaderno, Tecla::Enter), None);
    assert_eq!(
        esperar(&mut mapa, &cuaderno, 2.0),
        Some(Destino::Volar(Luna::Verdeluz))
    );
}

#[test]
fn se_puede_volver_al_titulo_y_repetir_la_historia() {
    let cuaderno = Cuaderno::default();
    let mut mapa = Mapa::nuevo();
    assert_eq!(
        pulsar(&mut mapa, &cuaderno, Tecla::Escape),
        Some(Destino::Portada)
    );
    assert_eq!(
        pulsar(&mut mapa, &cuaderno, Tecla::KeyC),
        Some(Destino::Historia(Luna::Verdeluz))
    );
}

#[test]
fn la_senial_nueva_lleva_a_cobre_hasta_la_luna_vecina() {
    let mut cuaderno = Cuaderno::default();
    cuaderno.anotar_medalla(Luna::Verdeluz, Some(Medalla::Bronce));
    let mut mapa = Mapa::nuevo();
    mapa.abrir(cuaderno.tomar_la_recien_abierta());
    esperar(&mut mapa, &cuaderno, 1.0);
    assert_eq!(mapa.elegida, Luna::Verdeluz);
    esperar(&mut mapa, &cuaderno, 2.0);
    assert_eq!(mapa.elegida, Luna::Vecina);
}

#[test]
fn volver_al_mapa_no_deja_una_salida_a_medias() {
    let cuaderno = Cuaderno::default();
    let mut mapa = Mapa::nuevo();
    pulsar(&mut mapa, &cuaderno, Tecla::Enter);
    assert!(esperar(&mut mapa, &cuaderno, 2.0).is_some());
    mapa.abrir(None);
    assert_eq!(esperar(&mut mapa, &cuaderno, 2.0), None);
}

#[test]
fn cobre_viaja_sin_saltos_entre_lunas() {
    let cuaderno = Cuaderno::default();
    let mut mapa = Mapa::nuevo();
    let mut antes = mapa.forma_de_cobre().w_axis;
    pulsar(&mut mapa, &cuaderno, Tecla::KeyD);
    for _ in 0..80 {
        mapa.actualizar(&Entrada::default(), &cuaderno, CUADRO);
        let ahora = mapa.forma_de_cobre().w_axis;
        assert!(ahora.distance(antes) < 0.6);
        antes = ahora;
    }
}

#[test]
fn cada_luna_abierta_tiene_su_tema() {
    let tema = |luna: Luna| {
        luna.itinerario()
            .map(|itinerario| Nivel::de(itinerario, false).tema())
    };
    assert_eq!(tema(Luna::Verdeluz), Some(TEMA_DE_VUELO));
    assert_eq!(tema(Luna::Vecina), Some(TEMA_DE_AGUAMANSA));
    assert_eq!(tema(Luna::Seca), None);
}

#[test]
fn la_drenadora_cambia_la_musica_y_al_vencerla_vuelve_la_de_la_luna() {
    let nivel = Nivel::de(Luna::Vecina.itinerario().unwrap(), false);
    let mut pelea = nivel.repetir_desde(Sector::Laguna);
    assert_eq!(pelea.tema(), TEMA_DE_LA_DRENADORA);
    pelea.anotar(&[Suceso::DrenadoraVencida]);
    assert_eq!(pelea.tema(), TEMA_DE_AGUAMANSA);
}
