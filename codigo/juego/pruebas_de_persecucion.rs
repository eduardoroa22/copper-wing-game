use glam::{Vec2, Vec3};

use super::{CAMPO_VISUAL_MAXIMO, Persecucion};
use crate::juego::arsenal::linea_de_tiro;
use crate::juego::morro::Morro;
use crate::juego::nave::LIMITE_DEL_CAMPO;

const CUADRO: f32 = 1.0 / 60.0;
const ASPECTO: f32 = 16.0 / 9.0;

fn morro_girado(mando: Vec2) -> Morro {
    let mut morro = Morro::default();
    for _ in 0..60 {
        morro.actualizar(mando, Vec2::ZERO, CUADRO);
    }
    morro
}

fn asentar(persecucion: &mut Persecucion, lugar: Vec2, morro: Morro) {
    for _ in 0..300 {
        persecucion.actualizar(lugar, Vec2::ZERO, morro, CUADRO);
    }
}

fn en_pantalla(persecucion: &Persecucion, punto: Vec3) -> Vec2 {
    let recortado = persecucion
        .camara(0.0)
        .vista_proyeccion(ASPECTO)
        .project_point3(punto);
    recortado.truncate()
}

#[test]
fn el_campo_extra_crece_sin_saltos_y_nunca_pasa_del_tope() {
    let mut persecucion = Persecucion::default();
    persecucion.fijar_campo_extra(40.0);
    let mut anterior = persecucion.camara(1.0).campo_visual.to_degrees();
    for _ in 0..240 {
        persecucion.actualizar(Vec2::ZERO, Vec2::ZERO, Morro::default(), CUADRO);
        let campo = persecucion.camara(1.0).campo_visual.to_degrees();
        assert!(campo <= CAMPO_VISUAL_MAXIMO + 0.001);
        assert!((campo - anterior).abs() <= 0.45);
        anterior = campo;
    }
    assert!((anterior - CAMPO_VISUAL_MAXIMO).abs() < 0.01);
}

#[test]
fn subiendo_a_la_izquierda_la_mira_queda_arriba_a_la_izquierda_de_la_nave() {
    let mut persecucion = Persecucion::default();
    let lugar = Vec2::new(-10.0, 8.0);
    let morro = morro_girado(Vec2::new(-1.0, 1.0));
    asentar(&mut persecucion, lugar, morro);
    let nave = en_pantalla(&persecucion, lugar.extend(0.0));
    let linea = linea_de_tiro(lugar.extend(0.0), morro);
    let marco = en_pantalla(&persecucion, linea.punto_a(30.0));
    let rombo = en_pantalla(&persecucion, linea.punto_a(80.0));
    assert!(nave.x < -0.1);
    assert!(marco.x < nave.x - 0.1 && marco.y > nave.y + 0.3);
    assert!(rombo.x < nave.x - 0.1 && rombo.y > nave.y + 0.3);
}

#[test]
fn la_nave_y_la_mira_caben_en_pantalla_en_todo_el_campo() {
    for esquina in [
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(-1.0, -1.0),
    ] {
        let mut persecucion = Persecucion::default();
        let lugar = esquina * LIMITE_DEL_CAMPO;
        let morro = morro_girado(esquina);
        asentar(&mut persecucion, lugar, morro);
        let nave = en_pantalla(&persecucion, lugar.extend(0.0));
        assert!(
            nave.x.abs() < 0.75 && nave.y.abs() < 0.75,
            "{esquina} {nave}"
        );
        let linea = linea_de_tiro(lugar.extend(0.0), morro);
        for profundidad in [30.0, 80.0] {
            let mira = en_pantalla(&persecucion, linea.punto_a(profundidad));
            assert!(mira.abs().max_element() < 0.9, "{esquina} {mira}");
        }
    }
}

#[test]
fn al_girar_fuerte_la_camara_se_alabea_poco() {
    let mut persecucion = Persecucion::default();
    asentar(&mut persecucion, Vec2::ZERO, morro_girado(Vec2::X));
    let alabeo = persecucion.camara(0.0).alabeo.to_degrees();
    assert!((-4.0 - 1e-3..-3.5).contains(&alabeo));
    asentar(&mut persecucion, Vec2::ZERO, Morro::default());
    assert!(persecucion.camara(0.0).alabeo.abs() < 1e-3);
}

#[test]
fn la_nave_nunca_baja_hasta_el_panel_de_radio() {
    let mut peor = f32::MAX;
    for x in [-1.0, 0.0, 1.0] {
        for mando in [
            Vec2::new(0.0, 1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(-1.0, 1.0),
            Vec2::ZERO,
            Vec2::new(0.0, -1.0),
        ] {
            let mut persecucion = Persecucion::default();
            let lugar = Vec2::new(x, -1.0) * LIMITE_DEL_CAMPO;
            let morro = morro_girado(mando);
            asentar(&mut persecucion, lugar, morro);
            peor = peor.min(en_pantalla(&persecucion, lugar.extend(0.0)).y);
        }
    }
    assert!(peor > -0.42, "{peor}");
}
