use super::ALTURA_DE_FLOTACION;

const ALTURA_A_RAS: f32 = 3.4;
const ALTURA_LIBRE: f32 = 7.5;
const CAIDA_QUE_DUELE: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Contacto {
    Ninguno,
    Salto,
    Choque,
}

pub fn cercania_al_agua(altura: f32) -> f32 {
    ((ALTURA_LIBRE - altura) / (ALTURA_LIBRE - ALTURA_A_RAS)).clamp(0.0, 1.0)
}

pub fn contacto_con_el_agua(altura: f32, velocidad_vertical: f32) -> Contacto {
    if altura > ALTURA_DE_FLOTACION || velocidad_vertical > 0.0 {
        Contacto::Ninguno
    } else if velocidad_vertical < -CAIDA_QUE_DUELE {
        Contacto::Choque
    } else {
        Contacto::Salto
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Contacto, cercania_al_agua, contacto_con_el_agua};

    #[test]
    fn el_frio_crece_al_bajar_y_se_apaga_arriba() {
        assert_eq!(cercania_al_agua(20.0), 0.0);
        assert_eq!(cercania_al_agua(2.0), 1.0);
        assert!(cercania_al_agua(5.0) > cercania_al_agua(6.5));
    }

    #[test]
    fn posarse_suave_rebota_y_caer_en_picado_duele() {
        assert_eq!(contacto_con_el_agua(3.0, -21.0), Contacto::Ninguno);
        assert_eq!(contacto_con_el_agua(1.2, -8.0), Contacto::Salto);
        assert_eq!(contacto_con_el_agua(1.2, -20.0), Contacto::Choque);
        assert_eq!(contacto_con_el_agua(1.0, 4.0), Contacto::Ninguno);
    }
}
