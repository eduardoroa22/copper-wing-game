use glam::Vec3;

use super::armas::TipoDeCanion;
use super::persecucion::FONDO_VISIBLE;
use crate::motor::Resplandor;

const TAMANIO_DEL_NUCLEO_DEL_LASER: f32 = 0.24;
const RADIO_DEL_TIRO: f32 = 1.9;
const HALO_DEL_TIRO: [f32; 4] = [1.2, 0.06, 0.03, 0.85];
const NUCLEO_DEL_TIRO: [f32; 3] = [1.0, 0.95, 0.62];
const TAMANIO_DEL_NUCLEO_DEL_TIRO: f32 = 0.27;
const RADIO_DE_LA_TOBERA: f32 = 0.55;
const RADIO_EXTRA_DE_LA_TOBERA: f32 = 0.7;
const HALO_DE_LA_TOBERA: [f32; 4] = [0.15, 0.85, 0.78, 0.0];
const NUCLEO_DE_LA_TOBERA: [f32; 3] = [0.8, 1.0, 0.96];
const TAMANIO_DEL_NUCLEO_DE_LA_TOBERA: f32 = 0.22;

pub fn de_la_municion(
    tipo: TipoDeCanion,
    trazos: impl Iterator<Item = (Vec3, Vec3)>,
) -> impl Iterator<Item = Resplandor> {
    let municion = tipo.municion();
    trazos.map(move |(centro, semieje)| {
        Resplandor::redondo(centro, municion.radio, municion.halo)
            .alargado(semieje)
            .con_nucleo(municion.nucleo, TAMANIO_DEL_NUCLEO_DEL_LASER)
    })
}

pub fn de_tiros_enemigos(
    trazos: impl Iterator<Item = (Vec3, Vec3)>,
) -> impl Iterator<Item = Resplandor> {
    trazos.map(|(centro, semieje)| {
        let paso = (centro.z / FONDO_VISIBLE).clamp(0.0, 1.0);
        Resplandor::redondo(centro, RADIO_DEL_TIRO * (1.0 - paso), HALO_DEL_TIRO)
            .alargado(semieje)
            .con_nucleo(NUCLEO_DEL_TIRO, TAMANIO_DEL_NUCLEO_DEL_TIRO)
    })
}

pub fn de_la_tobera(lugar: Vec3, intensidad: f32) -> Resplandor {
    let radio = RADIO_DE_LA_TOBERA + RADIO_EXTRA_DE_LA_TOBERA * intensidad.clamp(0.0, 1.0);
    Resplandor::redondo(lugar, radio, HALO_DE_LA_TOBERA)
        .con_nucleo(NUCLEO_DE_LA_TOBERA, TAMANIO_DEL_NUCLEO_DE_LA_TOBERA)
}

#[cfg(test)]
mod pruebas {
    use super::{de_la_municion, de_la_tobera, de_tiros_enemigos};
    use crate::juego::armas::TipoDeCanion;
    use glam::Vec3;

    #[test]
    fn laseres_y_tiros_se_distinguen_por_color_y_forma() {
        let trazo = [(Vec3::ZERO, Vec3::Z)];
        let laser = de_la_municion(TipoDeCanion::Laser, trazo.into_iter()).next();
        let tiro = de_tiros_enemigos(trazo.into_iter()).next();
        let (Some(laser), Some(tiro)) = (laser, tiro) else {
            panic!("faltan resplandores");
        };
        assert!(laser.color[1] > laser.color[0]);
        assert!(tiro.color[0] > tiro.color[1]);
        assert!(tiro.radio > laser.radio);
        assert_eq!(laser.eje, Vec3::Z);
    }

    #[test]
    fn un_tiro_que_ya_paso_a_la_nave_se_encoge() {
        let delante = de_tiros_enemigos([(Vec3::NEG_Z * 5.0, Vec3::Z)].into_iter()).next();
        let detras = de_tiros_enemigos([(Vec3::Z * 2.0, Vec3::Z)].into_iter()).next();
        let (Some(delante), Some(detras)) = (delante, detras) else {
            panic!("faltan resplandores");
        };
        assert!(detras.radio < delante.radio);
    }

    #[test]
    fn la_tobera_crece_con_el_motor() {
        assert!(de_la_tobera(Vec3::ZERO, 1.0).radio > de_la_tobera(Vec3::ZERO, 0.0).radio);
    }
}
