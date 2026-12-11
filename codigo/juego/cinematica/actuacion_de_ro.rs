use super::guion::{INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA};
use crate::motor::{Actuacion, Movimiento};
use crate::utilidades::avance_entre;

pub const EN_REPOSO: &str = "idle";
pub const MIRANDO_ALREDEDOR: &str = "look_around";
const DURACION_DEL_CAMBIO: f32 = 0.8;

pub fn reposo_de_ro(tiempo: f32) -> Movimiento {
    Movimiento {
        nombre: EN_REPOSO,
        instante: tiempo,
    }
}

pub fn actuacion_de_ro(tiempo: f32) -> Actuacion {
    let quieta = Actuacion::de(reposo_de_ro(tiempo));
    let entrada = avance_entre(
        tiempo,
        INICIO_DE_LA_SOMBRA,
        INICIO_DE_LA_SOMBRA + DURACION_DEL_CAMBIO,
    );
    let salida = avance_entre(
        tiempo,
        INICIO_DE_LA_LLEGADA - DURACION_DEL_CAMBIO,
        INICIO_DE_LA_LLEGADA,
    );
    let presencia = entrada - salida;
    if presencia <= 0.0 {
        return quieta;
    }
    let busqueda = Movimiento {
        nombre: MIRANDO_ALREDEDOR,
        instante: tiempo - INICIO_DE_LA_SOMBRA,
    };
    quieta.hacia(busqueda, presencia)
}

#[cfg(test)]
mod pruebas {
    use super::{EN_REPOSO, MIRANDO_ALREDEDOR, actuacion_de_ro};
    use crate::juego::cinematica::guion::{INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA};

    #[test]
    fn ro_solo_mira_alrededor_durante_la_sombra() {
        for tiempo in [5.0, 15.0, INICIO_DE_LA_SOMBRA, INICIO_DE_LA_LLEGADA, 58.0] {
            let actuacion = actuacion_de_ro(tiempo);
            assert_eq!(actuacion.base.nombre, EN_REPOSO);
            assert!(actuacion.siguiente.is_none());
        }
        let en_la_sombra = actuacion_de_ro(INICIO_DE_LA_SOMBRA + 5.0).siguiente;
        assert!(en_la_sombra.is_some_and(|(movimiento, avance)| {
            movimiento.nombre == MIRANDO_ALREDEDOR && avance == 1.0
        }));
    }
}
