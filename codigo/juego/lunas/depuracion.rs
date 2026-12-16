use super::{Cuaderno, Luna};
use crate::juego::medallas::Medalla;

const VARIABLE_DEL_MAPA: &str = "COPPER_WING_MAPA";
const VALOR_DE_LA_NOVEDAD: &str = "nueva";
const VALOR_DE_COMPLETADA: &str = "completada";
const PUNTAJE_DE_MUESTRA: u32 = 37_295;

fn valor_pedido() -> Option<String> {
    if cfg!(debug_assertions) {
        std::env::var(VARIABLE_DEL_MAPA).ok()
    } else {
        None
    }
}

pub fn inicio_en_el_mapa() -> bool {
    valor_pedido().is_some()
}

pub fn cuaderno_de_depuracion() -> Option<Cuaderno> {
    let valor = valor_pedido()?;
    let mut cuaderno = Cuaderno::default();
    if [VALOR_DE_LA_NOVEDAD, VALOR_DE_COMPLETADA].contains(&valor.as_str()) {
        cuaderno.anotar_puntaje(Luna::Verdeluz, PUNTAJE_DE_MUESTRA);
        cuaderno.anotar_medalla(Luna::Verdeluz, Some(Medalla::Plata));
    }
    if valor == VALOR_DE_COMPLETADA {
        cuaderno.tomar_la_recien_abierta();
    }
    Some(cuaderno)
}
