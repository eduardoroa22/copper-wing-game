use super::{Cambio, NIVEL_INICIAL, NIVEL_MAXIMO, Opciones};
use crate::motor::{Calidad, Entrada, Tecla};

fn pulsar(opciones: &mut Opciones, tecla: Tecla) -> Cambio {
    let mut entrada = Entrada::default();
    entrada.pulsar(tecla);
    opciones.actualizar(&entrada)
}

#[test]
fn lo_guardado_se_vuelve_a_leer_igual() {
    let mut opciones = Opciones::por_defecto();
    opciones.musica = 3;
    opciones.pantalla_completa = true;
    assert_eq!(Opciones::desde_texto(&opciones.a_texto()), opciones);
    opciones.calidad = Some(Calidad::Medio);
    opciones.efectos_de_velocidad = false;
    opciones.sensibilidad = 70;
    assert_eq!(Opciones::desde_texto(&opciones.a_texto()), opciones);
}

#[test]
fn un_archivo_roto_deja_los_valores_por_defecto() {
    let opciones = Opciones::desde_texto("musica=mucha\nefectos=99\nbasura");
    assert_eq!(opciones.musica, NIVEL_INICIAL);
    assert_eq!(opciones.efectos, NIVEL_MAXIMO);
}

#[test]
fn el_menu_cambia_volumenes_sin_salirse_y_alterna_la_pantalla() {
    let mut opciones = Opciones::por_defecto();
    for _ in 0..5 {
        pulsar(&mut opciones, Tecla::KeyD);
    }
    assert_eq!(opciones.musica, NIVEL_MAXIMO);
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(pulsar(&mut opciones, Tecla::KeyA), Cambio::Volumenes);
    assert_eq!(opciones.efectos, NIVEL_INICIAL - 1);
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(
        pulsar(&mut opciones, Tecla::Enter),
        Cambio::PantallaCompleta(true)
    );
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(
        pulsar(&mut opciones, Tecla::KeyA),
        Cambio::Calidad(Some(Calidad::Ultra))
    );
    assert_eq!(pulsar(&mut opciones, Tecla::KeyD), Cambio::Calidad(None));
    assert_eq!(
        pulsar(&mut opciones, Tecla::Enter),
        Cambio::Calidad(Some(Calidad::Bajo))
    );
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(
        pulsar(&mut opciones, Tecla::Enter),
        Cambio::EfectosDeVelocidad(false)
    );
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(pulsar(&mut opciones, Tecla::KeyA), Cambio::Sensibilidad);
    assert_eq!(opciones.sensibilidad, 90);
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(
        pulsar(&mut opciones, Tecla::Enter),
        Cambio::DisparoContinuo(true)
    );
    assert!(Opciones::desde_texto(&opciones.a_texto()).disparo_continuo);
    pulsar(&mut opciones, Tecla::ArrowDown);
    assert_eq!(pulsar(&mut opciones, Tecla::Enter), Cambio::Volver);
    assert_eq!(pulsar(&mut opciones, Tecla::Escape), Cambio::Volver);
}

#[test]
fn la_sensibilidad_se_queda_entre_cincuenta_y_ciento_cincuenta() {
    let mut opciones = Opciones::desde_texto("sensibilidad=400");
    assert_eq!(opciones.sensibilidad, 150);
    assert_eq!(Opciones::desde_texto("sensibilidad=nada").sensibilidad, 100);
    for _ in 0..5 {
        pulsar(&mut opciones, Tecla::ArrowDown);
    }
    for _ in 0..20 {
        pulsar(&mut opciones, Tecla::ArrowLeft);
    }
    assert_eq!(opciones.sensibilidad, 50);
    assert!((opciones.factor_de_sensibilidad() - 0.5).abs() < 1e-6);
}
