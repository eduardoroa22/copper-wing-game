use std::path::Path;

use crate::analizador::analizar;
use crate::falla::Falla;
use crate::lenguajes::Lenguaje;

pub const LIMITE_DE_LINEAS: usize = 300;

pub fn revisar_archivo(ruta: &Path, texto: &str, lenguaje: &Lenguaje) -> Vec<Falla> {
    let mut fallas = Vec::new();
    let total_de_lineas = texto.lines().count();
    if total_de_lineas > LIMITE_DE_LINEAS {
        fallas.push(Falla::nueva(
            ruta,
            None,
            format!("tiene {total_de_lineas} lineas y el maximo es {LIMITE_DE_LINEAS}"),
        ));
    }
    let analisis = analizar(texto, lenguaje);
    agregar_fallas(
        &mut fallas,
        ruta,
        &analisis.lineas_con_comentario,
        "comentario prohibido",
    );
    agregar_fallas(
        &mut fallas,
        ruta,
        &analisis.lineas_con_no_ascii,
        "caracter no ASCII fuera de una cadena: nombres sin tildes ni enies",
    );
    fallas
}

fn agregar_fallas(fallas: &mut Vec<Falla>, ruta: &Path, lineas: &[usize], motivo: &str) {
    fallas.extend(
        lineas
            .iter()
            .map(|&linea| Falla::nueva(ruta, Some(linea), motivo)),
    );
}
