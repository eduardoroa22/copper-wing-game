use crate::juego::sucesos::Suceso;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voz {
    Brujula,
    Ro,
}

pub struct Linea {
    pub desde: f32,
    pub hasta: f32,
    pub voz: Voz,
    pub texto: &'static str,
}

pub const INICIO_DEL_TALLER: f32 = 11.0;
pub const INICIO_DE_LA_SOMBRA: f32 = 24.0;
pub const INICIO_DEL_AVISO: f32 = 32.0;
pub const INICIO_DE_LA_LLEGADA: f32 = 44.0;
pub const SALIDA_DEL_ENJAMBRE: f32 = 51.0;
pub const INICIO_DEL_DESPEGUE: f32 = 61.0;
pub const MOMENTO_DEL_ARRANQUE: f32 = 70.5;
pub const INICIO_DEL_TITULO: f32 = 72.0;
pub const INICIO_DEL_CIERRE: f32 = 76.5;
pub const DURACION_TOTAL: f32 = 78.0;

pub const TITULO: &str = "ALA DE COBRE";
pub const AYUDA_PARA_SALTAR: &str = "ESPACIO: SALTAR";
pub const CABECERA_DEL_AVISO: &str = "TRANS. PRIORITARIA // EXPEDIENTE 7-B";
pub const AVISO: &str = "AVISO 7-B · CORPORACIÓN LA COSECHADORA\n\nRECOLECCIÓN PROGRAMADA DE VERDELUZ.\nNO OPONGA RESISTENCIA.\n\nGRACIAS POR SU COSECHA.";

pub const LINEAS: [Linea; 9] = [
    Linea {
        desde: 2.5,
        hasta: 9.5,
        voz: Voz::Brujula,
        texto: "Humedad del suelo, 62 %. Viento a favor. Día perfecto para regar.",
    },
    Linea {
        desde: 13.0,
        hasta: 18.5,
        voz: Voz::Brujula,
        texto: "Ese perno ya está apretado. Lo apretaste tres veces.",
    },
    Linea {
        desde: 19.5,
        hasta: 22.5,
        voz: Voz::Ro,
        texto: "Cuatro.",
    },
    Linea {
        desde: 47.0,
        hasta: 53.0,
        voz: Voz::Brujula,
        texto: "Según mis cálculos, la mejor opción es esconderse. Probabilidad de éxito: alta.",
    },
    Linea {
        desde: 53.5,
        hasta: 55.8,
        voz: Voz::Ro,
        texto: "¿Y la cosecha?",
    },
    Linea {
        desde: 56.8,
        hasta: 60.6,
        voz: Voz::Brujula,
        texto: "…Probabilidad de que haya cosecha mañana: baja.",
    },
    Linea {
        desde: 62.0,
        hasta: 63.6,
        voz: Voz::Ro,
        texto: "Engánchate.",
    },
    Linea {
        desde: 64.0,
        hasta: 67.0,
        voz: Voz::Brujula,
        texto: "Ya estoy enganchada. Lo estoy desde hace…",
    },
    Linea {
        desde: 67.2,
        hasta: 68.5,
        voz: Voz::Ro,
        texto: "Brújula.",
    },
];

pub const ULTIMA_LINEA: Linea = Linea {
    desde: 68.9,
    hasta: 70.2,
    voz: Voz::Brujula,
    texto: "Callada.",
};

pub const APRETONES_DEL_PERNO: [f32; 3] = [11.6, 12.3, 19.2];
pub const CLIC_DE_LAS_GAFAS: f32 = 53.4;
pub const CLIC_DEL_ENGANCHE: f32 = 63.8;

const PISTAS_DE_SONIDO: [(f32, Suceso); 9] = [
    (APRETONES_DEL_PERNO[0], Suceso::Llave),
    (APRETONES_DEL_PERNO[1], Suceso::Llave),
    (APRETONES_DEL_PERNO[2], Suceso::Llave),
    (INICIO_DE_LA_SOMBRA, Suceso::CosechadoraLlega),
    (INICIO_DEL_AVISO, Suceso::JefeAparece),
    (SALIDA_DEL_ENJAMBRE, Suceso::CosechadoraLlega),
    (CLIC_DE_LAS_GAFAS, Suceso::Llave),
    (CLIC_DEL_ENGANCHE, Suceso::Llave),
    (MOMENTO_DEL_ARRANQUE, Suceso::JefeEmbiste),
];

pub fn linea_en(tiempo: f32) -> Option<&'static Linea> {
    LINEAS
        .iter()
        .chain(std::iter::once(&ULTIMA_LINEA))
        .find(|linea| tiempo >= linea.desde && tiempo < linea.hasta)
}

pub fn pistas_entre(antes: f32, ahora: f32) -> Vec<Suceso> {
    PISTAS_DE_SONIDO
        .iter()
        .filter(|(momento, _)| *momento > antes && *momento <= ahora)
        .map(|(_, suceso)| *suceso)
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::{
        DURACION_TOTAL, LINEAS, PISTAS_DE_SONIDO, ULTIMA_LINEA, Voz, linea_en, pistas_entre,
    };
    use crate::juego::sucesos::Suceso;

    #[test]
    fn las_lineas_van_en_orden_y_no_se_pisan() {
        let todas: Vec<_> = LINEAS
            .iter()
            .chain(std::iter::once(&ULTIMA_LINEA))
            .collect();
        for pareja in todas.windows(2) {
            assert!(pareja[0].hasta <= pareja[1].desde);
        }
    }

    #[test]
    fn ro_habla_poco() {
        for linea in LINEAS.iter().filter(|linea| linea.voz == Voz::Ro) {
            assert!(linea.texto.split_whitespace().count() <= 6);
        }
    }

    #[test]
    fn cada_momento_tiene_como_mucho_una_linea() {
        assert!(linea_en(0.5).is_none());
        assert_eq!(linea_en(20.0).map(|linea| linea.texto), Some("Cuatro."));
        assert_eq!(linea_en(69.5).map(|linea| linea.texto), Some("Callada."));
    }

    #[test]
    fn cada_pista_suena_una_sola_vez() {
        let mut total = 0;
        let mut antes = 0.0;
        while antes < DURACION_TOTAL {
            let ahora = antes + 1.0 / 60.0;
            total += pistas_entre(antes, ahora).len();
            antes = ahora;
        }
        assert_eq!(total, PISTAS_DE_SONIDO.len());
    }

    #[test]
    fn el_cuarto_apreton_suena_justo_antes_de_cuatro() {
        let cuatro = LINEAS
            .iter()
            .find(|linea| linea.texto == "Cuatro.")
            .map_or(0.0, |linea| linea.desde);
        let apreton = pistas_entre(cuatro - 0.5, cuatro);
        assert_eq!(apreton, vec![Suceso::Llave]);
    }
}
