use std::collections::HashMap;

use super::catalogo_de_sonidos::{CON_ECO_EN_EL_INTERIOR, EFECTOS, efecto_de, efecto_del_interior};
use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdBucle, IdSonido};

pub const TEMA_DE_VUELO: &str = "tema_de_vuelo.ogg";
pub const TEMA_DE_AGUAMANSA: &str = "tema_de_aguamansa.ogg";
pub const TEMA_DE_LA_DRENADORA: &str = "tema_de_la_drenadora.ogg";
const SILENCIO_EN_DECIBELIOS: f32 = -60.0;
const MOTOR_EN_REPOSO: f32 = -15.0;
const MOTOR_A_FONDO: f32 = -7.0;
const RITMO_EN_REPOSO: f64 = 0.8;
const RITMO_A_FONDO: f64 = 1.4;
const HORNO_ENCENDIDO: f32 = -9.0;
const ROCE_LEJANO: f32 = -34.0;
const ROCE_A_RAS: f32 = -10.0;
const RITMO_DEL_ROCE_LEJANO: f64 = 0.9;
const RITMO_DEL_ROCE_A_RAS: f64 = 1.08;

struct Bucles {
    motor: Option<IdBucle>,
    horno: Option<IdBucle>,
    roce: Option<IdBucle>,
}

pub struct Sonidos {
    bucles: Bucles,
    efectos: HashMap<&'static str, IdSonido>,
    ecos: HashMap<&'static str, IdSonido>,
    dentro: bool,
}

impl Sonidos {
    pub fn crear(altavoz: &mut Altavoz) -> Self {
        for tema in [TEMA_DE_VUELO, TEMA_DE_AGUAMANSA, TEMA_DE_LA_DRENADORA] {
            altavoz.cargar_tema(tema);
        }
        let mut encender = |nombre: &str| {
            let sonido = altavoz.cargar_bucle(nombre);
            altavoz.iniciar_bucle(sonido, SILENCIO_EN_DECIBELIOS)
        };
        let bucles = Bucles {
            motor: encender("motor.ogg"),
            horno: encender("horno.ogg"),
            roce: encender("roce_del_agua.ogg"),
        };
        let efectos = EFECTOS
            .into_iter()
            .map(|nombre| (nombre, altavoz.cargar(&format!("{nombre}.ogg"))))
            .collect();
        let ecos = CON_ECO_EN_EL_INTERIOR
            .into_iter()
            .map(|nombre| (nombre, altavoz.cargar(&format!("{nombre}_eco.ogg"))))
            .collect();
        Self {
            bucles,
            efectos,
            ecos,
            dentro: false,
        }
    }

    pub fn ajustar_motor(&self, altavoz: &mut Altavoz, intensidad: Option<f32>) {
        if let Some(motor) = self.bucles.motor {
            let (volumen, ritmo) = nivel_del_motor(intensidad);
            altavoz.ajustar_bucle(motor, volumen, ritmo);
        }
        if let Some(horno) = self.bucles.horno {
            let volumen = if self.dentro && intensidad.is_some() {
                HORNO_ENCENDIDO
            } else {
                SILENCIO_EN_DECIBELIOS
            };
            altavoz.ajustar_bucle(horno, volumen, 1.0);
        }
    }

    pub fn ajustar_el_roce_del_agua(&self, altavoz: &mut Altavoz, fuerza: f32) {
        if let Some(roce) = self.bucles.roce {
            let (volumen, ritmo) = nivel_del_roce(fuerza);
            altavoz.ajustar_bucle(roce, volumen, ritmo);
        }
    }

    pub fn seguir_el_interior(&mut self, dentro: bool) {
        self.dentro = dentro;
    }

    pub fn anunciar(&self, sucesos: &[Suceso], altavoz: &mut Altavoz) {
        for sonido in sucesos.iter().filter_map(|suceso| self.sonido_de(*suceso)) {
            altavoz.reproducir(sonido);
        }
    }

    fn sonido_de(&self, suceso: Suceso) -> Option<IdSonido> {
        let nombre = efecto_del_interior(suceso).or_else(|| efecto_de(suceso))?;
        let eco = self.dentro.then(|| self.ecos.get(nombre)).flatten();
        eco.or_else(|| self.efectos.get(nombre)).copied()
    }
}

fn nivel_del_motor(intensidad: Option<f32>) -> (f32, f64) {
    let Some(fuerza) = intensidad.map(|fuerza| fuerza.clamp(0.0, 1.0)) else {
        return (SILENCIO_EN_DECIBELIOS, RITMO_EN_REPOSO);
    };
    (
        MOTOR_EN_REPOSO + (MOTOR_A_FONDO - MOTOR_EN_REPOSO) * fuerza,
        RITMO_EN_REPOSO + (RITMO_A_FONDO - RITMO_EN_REPOSO) * f64::from(fuerza),
    )
}

fn nivel_del_roce(fuerza: f32) -> (f32, f64) {
    let fuerza = fuerza.clamp(0.0, 1.0);
    if fuerza <= 0.0 {
        return (SILENCIO_EN_DECIBELIOS, RITMO_DEL_ROCE_LEJANO);
    }
    (
        ROCE_LEJANO + (ROCE_A_RAS - ROCE_LEJANO) * fuerza,
        RITMO_DEL_ROCE_LEJANO + (RITMO_DEL_ROCE_A_RAS - RITMO_DEL_ROCE_LEJANO) * f64::from(fuerza),
    )
}

#[cfg(test)]
mod pruebas {
    use super::{nivel_del_motor, nivel_del_roce};
    use crate::motor::ruta_de_sonido;

    #[test]
    fn los_bucles_vienen_con_el_juego() {
        for archivo in ["motor.ogg", "horno.ogg", "roce_del_agua.ogg"] {
            assert!(ruta_de_sonido(archivo).exists(), "{archivo}");
        }
    }

    #[test]
    fn el_motor_calla_sin_vuelo_y_sube_con_la_fuerza() {
        assert_eq!(nivel_del_motor(None).0, -60.0);
        assert!(nivel_del_motor(Some(1.0)).0 > nivel_del_motor(Some(0.0)).0);
        assert!(nivel_del_motor(Some(1.0)).1 > nivel_del_motor(Some(0.0)).1);
    }

    #[test]
    fn el_roce_calla_en_lo_alto_y_crece_al_bajar() {
        assert_eq!(nivel_del_roce(0.0).0, -60.0);
        assert!(nivel_del_roce(1.0).0 > nivel_del_roce(0.4).0);
        assert!(nivel_del_roce(0.4).0 > nivel_del_roce(0.1).0);
    }
}
