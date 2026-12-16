use glam::Vec3;

use super::guion::{
    INICIO_DE_LA_LLEGADA, INICIO_DE_LA_SOMBRA, INICIO_DEL_AVISO, INICIO_DEL_DESPEGUE,
    INICIO_DEL_TALLER, INICIO_DEL_TITULO, MOMENTO_DEL_ARRANQUE,
};
use super::puestos::{
    COSECHADORA_A_LO_LEJOS, ENGANCHE_DE_BRUJULA, LUGAR_DE_COBRE_EN_TIERRA, cabeza_de_ro, de_cobre,
    en_el_taller, lugar_de_brujula, lugar_de_cobre, pies_de_ro,
};
use crate::motor::Camara;
use crate::utilidades::avance_entre;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plano {
    Amanecer,
    TallerConCobre,
    RoYBrujula,
    ContraplanoDeRo,
    Sombra,
    LlegadaGeneral,
    TrasRo,
    GafasDeRo,
    OjoDeBrujula,
    Tobera,
    Enganche,
    Arranque,
    Titulo,
}

pub const CORTES: [(f32, Plano); 14] = [
    (0.0, Plano::Amanecer),
    (INICIO_DEL_TALLER, Plano::TallerConCobre),
    (13.0, Plano::RoYBrujula),
    (18.5, Plano::ContraplanoDeRo),
    (INICIO_DE_LA_SOMBRA, Plano::Sombra),
    (INICIO_DE_LA_LLEGADA, Plano::LlegadaGeneral),
    (47.0, Plano::TrasRo),
    (53.0, Plano::GafasDeRo),
    (56.3, Plano::OjoDeBrujula),
    (INICIO_DEL_DESPEGUE, Plano::Tobera),
    (64.0, Plano::Enganche),
    (67.2, Plano::Tobera),
    (MOMENTO_DEL_ARRANQUE, Plano::Arranque),
    (INICIO_DEL_TITULO, Plano::Titulo),
];

const TOBERA: Vec3 = Vec3::new(-0.14, -0.53, 1.87);
const RITMO_DEL_FONDO_EN_EL_AVISO: f32 = 0.2;
const TEMBLOR_DEL_MOTOR: (f32, f32) = (0.05, 0.3);
const GOLPE_DEL_ARRANQUE: f32 = 0.6;
const MOMENTO_DEL_GOLPE: f32 = 71.6;
const DURACION_DEL_GOLPE: f32 = 0.35;
const ESCALA_DEL_TEMBLOR: f32 = 0.7;
const ESCALA_DEL_TEMBLOR_ANTE_LA_TOBERA: f32 = 0.1;
const PUESTO_DEL_ARRANQUE: Vec3 = Vec3::new(7.5, 1.4, -7.0);
const ADELANTO_DEL_ARRANQUE: Vec3 = Vec3::new(0.0, 0.4, -1.5);

pub fn plano_en(tiempo: f32) -> (Plano, f32) {
    CORTES
        .iter()
        .rev()
        .find(|(desde, _)| tiempo >= *desde)
        .map_or((Plano::Amanecer, 0.0), |(desde, plano)| {
            (*plano, tiempo - desde)
        })
}

fn camara(posicion: Vec3, objetivo: Vec3, grados: f32) -> Camara {
    Camara {
        posicion,
        objetivo,
        campo_visual: grados.to_radians(),
        plano_cercano: 0.1,
        plano_lejano: 1500.0,
        alabeo: 0.0,
    }
}

pub fn camara_en(tiempo: f32) -> Camara {
    let (plano, dentro) = plano_en(tiempo);
    let base = encuadrar(plano, tiempo, dentro);
    let fuerza = fuerza_del_temblor(tiempo);
    let temblor = Vec3::new((tiempo * 61.0).sin(), (tiempo * 47.0).cos(), 0.0)
        * fuerza
        * escala_del_temblor(plano);
    Camara {
        posicion: base.posicion + temblor,
        objetivo: base.objetivo + temblor,
        ..base
    }
}

fn encuadrar(plano: Plano, tiempo: f32, dentro: f32) -> Camara {
    match plano {
        Plano::Amanecer => amanecer(tiempo),
        Plano::TallerConCobre => {
            let empuje = dentro * 0.03;
            let posicion = en_el_taller(Vec3::new(5.2, -0.5, 4.6));
            let objetivo = en_el_taller(Vec3::new(0.4, -0.35, 0.6));
            camara(posicion.lerp(objetivo, empuje), objetivo, 35.0)
        }
        Plano::RoYBrujula => {
            let posicion = en_el_taller(Vec3::new(-1.3, -0.45, 5.6));
            let objetivo = en_el_taller(Vec3::new(1.1, 0.3, 1.6));
            let zum = avance_entre(dentro, 0.0, 5.5);
            camara(posicion, objetivo, 38.0 - 4.0 * zum)
        }
        Plano::ContraplanoDeRo => {
            let posicion = en_el_taller(Vec3::new(-0.2, 0.9, 3.7));
            camara(posicion, cabeza_de_ro() - Vec3::Y * 0.35, 36.0)
        }
        Plano::Sombra => sombra(tiempo),
        Plano::LlegadaGeneral => {
            let posicion = Vec3::new(4.5 - 0.3 * dentro, 1.6, 9.0);
            camara(posicion, Vec3::new(-10.0, 30.0, -450.0), 50.0)
        }
        Plano::TrasRo => {
            let posicion = pies_de_ro() + Vec3::new(-1.0 + 0.08 * dentro, 0.6, 6.2);
            camara(posicion, COSECHADORA_A_LO_LEJOS, 42.0)
        }
        Plano::GafasDeRo => {
            let posicion = en_el_taller(Vec3::new(3.6, -0.25, 1.0));
            camara(posicion, cabeza_de_ro() - Vec3::Y * 0.2, 35.0)
        }
        Plano::OjoDeBrujula => {
            let brujula = lugar_de_brujula(tiempo);
            let posicion = brujula + Vec3::new(0.35, 0.05, 1.45 - 0.04 * dentro);
            camara(posicion, brujula - Vec3::Y * 0.04, 34.0)
        }
        Plano::Tobera => {
            let cobre = LUGAR_DE_COBRE_EN_TIERRA;
            let posicion = cobre + TOBERA + Vec3::new(0.0, 0.8, 3.0);
            camara(posicion, cobre + Vec3::new(0.0, 0.3, -6.0), 42.0)
        }
        Plano::Arranque => camara(
            PUESTO_DEL_ARRANQUE,
            lugar_de_cobre(tiempo) + ADELANTO_DEL_ARRANQUE,
            40.0,
        ),
        Plano::Enganche => {
            let enganche = de_cobre(tiempo, ENGANCHE_DE_BRUJULA);
            let posicion = enganche + Vec3::new(1.7, 0.35, 1.9);
            camara(posicion, enganche - Vec3::Y * 0.2, 38.0)
        }
        Plano::Titulo => camara(
            Vec3::new(2.0, -0.6, 9.0),
            Vec3::new(0.0, 36.0, -100.0),
            50.0,
        ),
    }
}

fn amanecer(tiempo: f32) -> Camara {
    let paseo = avance_entre(tiempo, 0.0, INICIO_DEL_TALLER);
    let posicion = Vec3::new(-38.0, 9.0, 42.0).lerp(Vec3::new(-14.0, 4.0, 20.0), paseo);
    let objetivo = Vec3::new(0.0, -1.0, -30.0).lerp(Vec3::ZERO, paseo);
    camara(posicion, objetivo, 40.0)
}

fn sombra(tiempo: f32) -> Camara {
    let propio = tiempo.min(INICIO_DEL_AVISO) - INICIO_DE_LA_SOMBRA
        + (tiempo - INICIO_DEL_AVISO).max(0.0) * RITMO_DEL_FONDO_EN_EL_AVISO;
    let duracion = INICIO_DEL_AVISO - INICIO_DE_LA_SOMBRA;
    let inclinacion = avance_entre(propio, 0.0, duracion);
    let posicion = Vec3::new(2.6 - 0.06 * propio, -0.8, 6.5 + 0.04 * propio);
    let objetivo = Vec3::new(-0.5, 2.0 + 3.0 * inclinacion, -8.0);
    camara(posicion, objetivo, 45.0)
}

fn escala_del_temblor(plano: Plano) -> f32 {
    match plano {
        Plano::Tobera => ESCALA_DEL_TEMBLOR_ANTE_LA_TOBERA,
        _ => ESCALA_DEL_TEMBLOR,
    }
}

fn fuerza_del_temblor(tiempo: f32) -> f32 {
    if tiempo >= INICIO_DEL_TITULO {
        return 0.0;
    }
    let (minima, maxima) = TEMBLOR_DEL_MOTOR;
    let motor = if (INICIO_DEL_DESPEGUE + 5.0..MOMENTO_DEL_ARRANQUE).contains(&tiempo) {
        minima
            + (maxima - minima)
                * avance_entre(tiempo, INICIO_DEL_DESPEGUE + 5.0, MOMENTO_DEL_ARRANQUE)
    } else if tiempo >= MOMENTO_DEL_ARRANQUE {
        maxima * (1.0 - avance_entre(tiempo, MOMENTO_DEL_ARRANQUE, MOMENTO_DEL_GOLPE))
    } else {
        0.0
    };
    let desde_el_golpe = tiempo - MOMENTO_DEL_GOLPE;
    let golpe = if (0.0..DURACION_DEL_GOLPE).contains(&desde_el_golpe) {
        GOLPE_DEL_ARRANQUE * (1.0 - desde_el_golpe / DURACION_DEL_GOLPE)
    } else {
        0.0
    };
    motor.max(golpe)
}

#[cfg(test)]
mod pruebas {
    use super::{CORTES, Plano, camara_en, plano_en};
    use crate::juego::cinematica::guion::{
        DURACION_TOTAL, INICIO_DEL_TITULO, MOMENTO_DEL_ARRANQUE,
    };
    use crate::juego::cinematica::puestos::lugar_de_cobre;

    #[test]
    fn los_cortes_van_en_orden_y_ninguno_dura_menos_de_un_segundo_y_medio() {
        for pareja in CORTES.windows(2) {
            assert!(pareja[1].0 - pareja[0].0 >= 1.5);
        }
        let ultimo = CORTES.last().map_or(0.0, |corte| corte.0);
        assert!(DURACION_TOTAL - ultimo >= 1.5);
    }

    #[test]
    fn cada_momento_tiene_su_plano() {
        assert_eq!(plano_en(0.0).0, Plano::Amanecer);
        assert_eq!(plano_en(20.0).0, Plano::ContraplanoDeRo);
        assert_eq!(plano_en(58.0).0, Plano::OjoDeBrujula);
        assert_eq!(plano_en(77.0).0, Plano::Titulo);
    }

    #[test]
    fn el_titulo_no_tiembla() {
        let quieta = camara_en(INICIO_DEL_TITULO + 0.5);
        let mas_tarde = camara_en(INICIO_DEL_TITULO + 2.5);
        assert_eq!(quieta.posicion, mas_tarde.posicion);
        assert_eq!(quieta.objetivo, mas_tarde.objetivo);
    }

    #[test]
    fn en_el_arranque_cobre_sale_en_cuadro_y_cerca() {
        for desde in [0.1, 0.5, 0.8] {
            let tiempo = MOMENTO_DEL_ARRANQUE + desde;
            let camara = camara_en(tiempo);
            let cobre = lugar_de_cobre(tiempo);
            let recorte = camara.vista_proyeccion(16.0 / 9.0) * cobre.extend(1.0);
            let pantalla = recorte.truncate().truncate() / recorte.w;
            assert!(recorte.w > 0.0);
            assert!(pantalla.abs().max_element() < 0.6);
            assert!(camara.posicion.distance(cobre) < 20.0);
        }
    }
}
