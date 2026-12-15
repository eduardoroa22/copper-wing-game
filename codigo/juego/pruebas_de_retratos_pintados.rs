use super::{
    RetratosPintados, archivo_de, archivo_de_la_boca, opacidad_del_fundido, vida_del_retrato,
};
use crate::juego::boca::Boca;
use crate::juego::gestos::{Gesto, GestoDeBrujula, GestoDeRo};
use crate::juego::radio::MARCO_DEL_RETRATO;
use crate::juego::transmisiones::{Hablante, Semblante};
use crate::motor::{Calidad, IdIlustracion};

const LADO_DE_LOS_RETRATOS: u32 = 512;

fn semblante(gesto: Gesto, anterior: Option<Gesto>, tiempo: f32) -> Semblante {
    Semblante {
        gesto,
        anterior,
        tiempo,
        reloj: 3.0,
        boca: Boca::Cerrada,
    }
}

fn solo_la_seria_de_ro() -> RetratosPintados {
    let mut retratos = RetratosPintados::default();
    *retratos.casilla(Gesto::Ro(GestoDeRo::Seria)) = Some(IdIlustracion::de_prueba(7));
    retratos
}

#[test]
fn sin_imagenes_se_pide_el_retrato_3d() {
    let retratos = RetratosPintados::default();
    for gesto in Gesto::todos() {
        assert!(
            retratos
                .ilustraciones(&semblante(gesto, None, 1.0))
                .is_none()
        );
    }
}

#[test]
fn si_falta_un_gesto_se_usa_la_cara_por_defecto_y_si_falta_todo_el_3d() {
    let retratos = solo_la_seria_de_ro();
    let lista = retratos
        .ilustraciones(&semblante(Gesto::Ro(GestoDeRo::Alerta), None, 1.0))
        .expect("cae en la cara seria");
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].id, IdIlustracion::de_prueba(7));
    assert_eq!(lista[0].marco, Some(MARCO_DEL_RETRATO));
    let brujula = semblante(Gesto::Brujula(GestoDeBrujula::Verde), None, 1.0);
    assert!(retratos.ilustraciones(&brujula).is_none());
}

#[test]
fn al_cambiar_de_gesto_el_nuevo_se_funde_sobre_el_anterior() {
    let mut retratos = solo_la_seria_de_ro();
    *retratos.casilla(Gesto::Ro(GestoDeRo::Sonrisa)) = Some(IdIlustracion::de_prueba(8));
    let sonrisa = Gesto::Ro(GestoDeRo::Sonrisa);
    let seria = Some(Gesto::Ro(GestoDeRo::Seria));
    let al_empezar = retratos
        .ilustraciones(&semblante(sonrisa, seria, 0.1))
        .expect("hay retratos");
    assert_eq!(al_empezar.len(), 2);
    assert_eq!(al_empezar[0].id, IdIlustracion::de_prueba(7));
    assert_eq!(al_empezar[1].id, IdIlustracion::de_prueba(8));
    assert!(al_empezar[1].opacidad > 0.0 && al_empezar[1].opacidad < 1.0);
    let despues = retratos
        .ilustraciones(&semblante(sonrisa, seria, 0.3))
        .expect("hay retratos");
    assert_eq!(despues.len(), 1);
    assert_eq!(despues[0].opacidad, 1.0);
}

#[test]
fn el_fundido_es_rapido_y_suave() {
    assert_eq!(opacidad_del_fundido(0.0), 0.0);
    assert!(opacidad_del_fundido(0.125) > 0.4 && opacidad_del_fundido(0.125) < 0.6);
    assert_eq!(opacidad_del_fundido(0.25), 1.0);
}

#[test]
fn ro_respira_entre_el_cien_y_el_ciento_dos_y_brujula_flota() {
    let mut zoom_minimo = f32::MAX;
    let mut zoom_maximo = f32::MIN;
    let mut alturas = (f32::MAX, f32::MIN);
    for paso in 0..600 {
        let reloj = paso as f32 * 0.02;
        let (zoom, _) = vida_del_retrato(Hablante::Ro, reloj);
        zoom_minimo = zoom_minimo.min(zoom);
        zoom_maximo = zoom_maximo.max(zoom);
        let (zoom_de_brujula, deriva) = vida_del_retrato(Hablante::Brujula, reloj);
        assert!(zoom_de_brujula > 1.0);
        alturas = (alturas.0.min(deriva.y), alturas.1.max(deriva.y));
    }
    assert!((1.0..1.001).contains(&zoom_minimo));
    assert!(zoom_maximo <= 1.02 + 1e-5 && zoom_maximo > 1.019);
    assert!(alturas.1 - alturas.0 > 0.02);
}

#[test]
fn los_archivos_siguen_el_nombre_de_cada_gesto() {
    assert_eq!(
        archivo_de(Gesto::Ro(GestoDeRo::Seria)),
        "retrato_ro_seria.jpg"
    );
    assert_eq!(
        archivo_de(Gesto::Brujula(GestoDeBrujula::Azul)),
        "retrato_brujula_azul.jpg"
    );
    for gesto in Gesto::todos() {
        let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("recursos/texturas")
            .join(archivo_de(gesto));
        let medidas = image::image_dimensions(&ruta).expect("el retrato se puede leer");
        assert_eq!(medidas, (LADO_DE_LOS_RETRATOS, LADO_DE_LOS_RETRATOS));
    }
}

#[test]
fn en_calidad_baja_los_retratos_no_se_reducen() {
    assert!(Calidad::Bajo.lado_maximo_de_ilustracion() >= LADO_DE_LOS_RETRATOS);
}

#[test]
fn al_hablar_cambia_la_boca_y_el_fundido_sigue_igual() {
    let mut retratos = solo_la_seria_de_ro();
    let seria = Gesto::Ro(GestoDeRo::Seria);
    if let Some(casilla) = retratos.casilla_de_la_boca(seria, Boca::Abierta) {
        *casilla = Some(IdIlustracion::de_prueba(9));
    }
    let hablando = |boca| Semblante {
        boca,
        ..semblante(seria, None, 1.0)
    };
    let cara = |boca| retratos.ilustraciones(&hablando(boca)).expect("retrato")[0].id;
    assert_eq!(cara(Boca::Abierta), IdIlustracion::de_prueba(9));
    assert_eq!(cara(Boca::Media), IdIlustracion::de_prueba(7));
}

#[test]
fn cada_gesto_con_cara_tiene_dos_bocas_pintadas() {
    let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("recursos/texturas");
    for gesto in Gesto::todos().filter(|gesto| gesto.hablante() != Hablante::Brujula) {
        let pintadas = Boca::TODAS
            .into_iter()
            .filter(|boca| carpeta.join(archivo_de_la_boca(gesto, *boca)).exists())
            .count();
        assert_eq!(pintadas, 2, "{gesto:?}");
    }
}
