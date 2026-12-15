use std::f32::consts::PI;

use glam::Vec3;

use super::amenazas::Blanco;
use super::arsenal::{RADIO_DEL_LASER, VELOCIDAD_DEL_LASER, VIDA_DEL_LASER};
use super::morro::LineaDeTiro;

const CERCANIA_MINIMA: f32 = 3.0;
const ANGULO_DE_ASISTENCIA: f32 = 2.75 * PI / 180.0;

struct Encuentro {
    previsto: Vec3,
    error: f32,
    tolerancia: f32,
}

pub fn hay_blanco_en_la_linea(linea: LineaDeTiro, blancos: &[Blanco], holgura: f32) -> bool {
    blancos
        .iter()
        .any(|blanco| esta_en_la_linea(linea, blanco, holgura))
}

pub fn esta_en_la_linea(linea: LineaDeTiro, blanco: &Blanco, holgura: f32) -> bool {
    encontrar(linea, blanco, holgura)
        .is_some_and(|encuentro| encuentro.error <= encuentro.tolerancia)
}

pub fn destino_asistido(linea: LineaDeTiro, blancos: &[Blanco]) -> Option<Vec3> {
    blancos
        .iter()
        .filter_map(|blanco| encontrar(linea, blanco, 0.0))
        .filter(|encuentro| encuentro.error <= encuentro.tolerancia)
        .min_by(|uno, otro| (uno.error / uno.tolerancia).total_cmp(&(otro.error / otro.tolerancia)))
        .map(|encuentro| encuentro.previsto)
}

fn encontrar(linea: LineaDeTiro, blanco: &Blanco, holgura: f32) -> Option<Encuentro> {
    let centro = blanco.centro;
    let profundidad = linea.origen.z - centro.z;
    let cierre = VELOCIDAD_DEL_LASER * -linea.rumbo.z + blanco.velocidad.z;
    if profundidad <= CERCANIA_MINIMA || cierre <= 0.0 {
        return None;
    }
    let vuelo = profundidad / cierre;
    if vuelo > VIDA_DEL_LASER {
        return None;
    }
    let previsto = centro + blanco.velocidad * vuelo;
    let laser = linea.origen + linea.rumbo * VELOCIDAD_DEL_LASER * vuelo;
    let asistencia = (linea.origen.z - previsto.z) * ANGULO_DE_ASISTENCIA.tan();
    Some(Encuentro {
        previsto,
        error: previsto.truncate().distance(laser.truncate()),
        tolerancia: blanco.radio + RADIO_DEL_LASER + holgura + asistencia,
    })
}

#[cfg(test)]
mod pruebas {
    use super::destino_asistido;
    use crate::juego::amenazas::Blanco;
    use crate::juego::arsenal::{linea_de_tiro, trayectoria_asistida};
    use crate::juego::morro::Morro;
    use glam::Vec3;

    fn quieto(centro: Vec3) -> Blanco {
        Blanco {
            centro,
            velocidad: Vec3::ZERO,
            radio: 2.0,
        }
    }

    #[test]
    fn la_asistencia_corrige_un_tiro_casi_certero_y_no_uno_errado() {
        let linea = linea_de_tiro(Vec3::ZERO, Morro::default());
        let casi = quieto(Vec3::new(6.0, 3.0, -100.0));
        let lejos = quieto(Vec3::new(14.0, 0.0, -100.0));
        assert_eq!(destino_asistido(linea, &[lejos]), None);
        let destino = destino_asistido(linea, &[lejos, casi]);
        assert_eq!(destino, Some(casi.centro));
        for lado in [-1.0, 1.0] {
            let (salida, velocidad) =
                trayectoria_asistida(Vec3::ZERO, Morro::default(), lado, destino);
            let vuelo = (casi.centro.z - salida.z) / velocidad.z;
            assert!((salida + velocidad * vuelo).distance(casi.centro) < 1e-3);
        }
    }
}
