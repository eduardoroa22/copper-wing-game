use glam::Vec2;

use super::guion::INICIO_DEL_DESPEGUE;
use crate::juego::laminas::{Laminas, Vineta};
use crate::motor::Ilustracion;
use crate::utilidades::avance_entre;

const ZOOM_FINAL: f32 = 1.08;

pub struct Toma {
    pub desde: f32,
    pub hasta: f32,
    pub vineta: Vineta,
    pub deriva: Vec2,
}

pub const TOMAS: [Toma; 3] = [
    Toma {
        desde: 18.5,
        hasta: 22.6,
        vineta: Vineta::Llave,
        deriva: Vec2::new(0.03, 0.0),
    },
    Toma {
        desde: 53.0,
        hasta: 56.3,
        vineta: Vineta::Gafas,
        deriva: Vec2::new(0.025, -0.02),
    },
    Toma {
        desde: 56.3,
        hasta: INICIO_DEL_DESPEGUE,
        vineta: Vineta::OjoAzul,
        deriva: Vec2::new(0.025, 0.0),
    },
];

pub fn toma_en(tiempo: f32) -> Option<&'static Toma> {
    TOMAS
        .iter()
        .find(|toma| (toma.desde..toma.hasta).contains(&tiempo))
}

pub fn vineta_en(laminas: &Laminas, tiempo: f32) -> Option<Ilustracion> {
    let toma = toma_en(tiempo)?;
    let avance = avance_entre(tiempo, toma.desde, toma.hasta);
    laminas
        .vineta(toma.vineta)
        .map(|lamina| lamina.con_acercamiento(avance, ZOOM_FINAL, toma.deriva))
}

#[cfg(test)]
mod pruebas {
    use super::{TOMAS, toma_en};
    use crate::juego::cinematica::guion::{
        APRETONES_DEL_PERNO, CLIC_DE_LAS_GAFAS, DURACION_TOTAL, LINEAS,
    };
    use crate::juego::laminas::Vineta;

    const DURACION_MINIMA: f32 = 3.0;
    const SUBTITULOS: [(Vineta, &str); 3] = [
        (Vineta::Llave, "Cuatro."),
        (Vineta::Gafas, "¿Y la cosecha?"),
        (
            Vineta::OjoAzul,
            "…Probabilidad de que haya cosecha mañana: baja.",
        ),
    ];

    #[test]
    fn las_vinetas_van_en_orden_y_no_se_pisan() {
        for toma in &TOMAS {
            assert!(toma.hasta - toma.desde >= DURACION_MINIMA);
            assert!(toma.hasta <= DURACION_TOTAL);
        }
        for pareja in TOMAS.windows(2) {
            assert!(pareja[0].hasta <= pareja[1].desde);
        }
    }

    #[test]
    fn cada_vineta_cubre_entero_su_subtitulo() {
        for (vineta, subtitulo) in SUBTITULOS {
            let toma = TOMAS
                .iter()
                .find(|toma| toma.vineta == vineta)
                .expect("cada vineta tiene su toma");
            let linea = LINEAS
                .iter()
                .find(|linea| linea.texto == subtitulo)
                .expect("el subtitulo de la vineta existe en el guion");
            assert!(toma.desde <= linea.desde, "{subtitulo}");
            assert!(toma.hasta >= linea.hasta, "{subtitulo}");
        }
    }

    #[test]
    fn la_llave_y_las_gafas_suenan_dentro_de_su_vineta() {
        let golpe = APRETONES_DEL_PERNO[2];
        assert_eq!(toma_en(golpe).map(|toma| toma.vineta), Some(Vineta::Llave));
        assert_eq!(
            toma_en(CLIC_DE_LAS_GAFAS).map(|toma| toma.vineta),
            Some(Vineta::Gafas)
        );
        assert_eq!(toma_en(58.0).map(|toma| toma.vineta), Some(Vineta::OjoAzul));
        assert!(toma_en(23.0).is_none());
        assert!(toma_en(10.0).is_none());
    }

    #[test]
    fn la_deriva_no_saca_el_encuadre_de_la_imagen() {
        let holgura = (1.0 - 1.0 / super::ZOOM_FINAL) * 0.5;
        for toma in &TOMAS {
            assert!(toma.deriva.abs().max_element() <= holgura);
        }
    }
}
