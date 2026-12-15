use super::sucesos::Suceso;
use crate::motor::{Altavoz, IdBucle, IdSonido};

const ROCE: &str = "roce_del_agua.ogg";
const SALTO: &str = "salto_en_el_agua.ogg";
const CHOQUE: &str = "choque_con_el_agua.ogg";
const TIRO: &str = "tiro_en_el_agua.ogg";
const HUNDIMIENTO: &str = "hundimiento.ogg";
const SILENCIO_EN_DECIBELIOS: f32 = -60.0;
const ROCE_LEJANO: f32 = -26.0;
const ROCE_A_RAS: f32 = -5.0;
const RITMO_LEJANO: f64 = 0.9;
const RITMO_A_RAS: f64 = 1.08;

pub struct SonidosDelAgua {
    roce: Option<IdBucle>,
    salto: IdSonido,
    choque: IdSonido,
    tiro: IdSonido,
    hundimiento: IdSonido,
}

impl SonidosDelAgua {
    pub fn crear(altavoz: &mut Altavoz) -> Self {
        let roce = altavoz.cargar_bucle(ROCE);
        Self {
            roce: altavoz.iniciar_bucle(roce, SILENCIO_EN_DECIBELIOS),
            salto: altavoz.cargar(SALTO),
            choque: altavoz.cargar(CHOQUE),
            tiro: altavoz.cargar(TIRO),
            hundimiento: altavoz.cargar(HUNDIMIENTO),
        }
    }

    pub fn ajustar_el_roce(&self, altavoz: &mut Altavoz, cercania: f32) {
        if let Some(roce) = self.roce {
            let (volumen, ritmo) = nivel_del_roce(cercania);
            altavoz.ajustar_bucle(roce, volumen, ritmo);
        }
    }

    pub fn de(&self, suceso: Suceso) -> Option<IdSonido> {
        match suceso {
            Suceso::AguaGolpeada => Some(self.salto),
            Suceso::AguaEmbestida => Some(self.choque),
            Suceso::TiroEnElAgua => Some(self.tiro),
            Suceso::NaveHundida => Some(self.hundimiento),
            _ => None,
        }
    }
}

fn nivel_del_roce(cercania: f32) -> (f32, f64) {
    let cercania = cercania.clamp(0.0, 1.0);
    if cercania <= 0.0 {
        return (SILENCIO_EN_DECIBELIOS, RITMO_LEJANO);
    }
    let volumen = ROCE_LEJANO + (ROCE_A_RAS - ROCE_LEJANO) * cercania.sqrt();
    let ritmo = RITMO_LEJANO + (RITMO_A_RAS - RITMO_LEJANO) * f64::from(cercania);
    (volumen, ritmo)
}

#[cfg(test)]
mod pruebas {
    use super::{CHOQUE, HUNDIMIENTO, ROCE, SALTO, TIRO, nivel_del_roce};
    use crate::motor::ruta_de_sonido;

    #[test]
    fn los_sonidos_del_agua_vienen_con_el_juego() {
        for nombre in [ROCE, SALTO, CHOQUE, TIRO, HUNDIMIENTO] {
            assert!(ruta_de_sonido(nombre).exists(), "{nombre}");
        }
    }

    #[test]
    fn el_roce_calla_en_lo_alto_y_crece_al_bajar() {
        assert_eq!(nivel_del_roce(0.0).0, -60.0);
        assert!(nivel_del_roce(1.0).0 > nivel_del_roce(0.4).0);
        assert!(nivel_del_roce(0.4).0 > nivel_del_roce(0.1).0);
    }
}
