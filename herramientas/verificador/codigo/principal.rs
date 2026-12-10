mod analizador;
mod falla;
mod lector;
mod lenguajes;
mod recorrido;
mod reglas;

#[cfg(test)]
mod pruebas;

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use falla::Falla;

fn main() -> ExitCode {
    let raiz = obtener_raiz();
    match revisar_proyecto(&raiz) {
        Ok(fallas) => informar(&fallas),
        Err(error) => {
            eprintln!("No se pudo revisar {}: {error}", raiz.display());
            ExitCode::FAILURE
        }
    }
}

fn obtener_raiz() -> PathBuf {
    env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

fn revisar_proyecto(raiz: &Path) -> io::Result<Vec<Falla>> {
    let mut fallas = Vec::new();
    for ruta in recorrido::listar_archivos(raiz)? {
        if let Some(lenguaje) = lenguajes::lenguaje_de(&ruta) {
            let texto = fs::read_to_string(&ruta)?;
            let ruta_relativa = ruta.strip_prefix(raiz).unwrap_or(&ruta);
            fallas.extend(reglas::revisar_archivo(ruta_relativa, &texto, lenguaje));
        }
    }
    Ok(fallas)
}

fn informar(fallas: &[Falla]) -> ExitCode {
    if fallas.is_empty() {
        println!(
            "Convenciones OK: sin comentarios, archivos de maximo {} lineas y nombres ASCII.",
            reglas::LIMITE_DE_LINEAS
        );
        return ExitCode::SUCCESS;
    }
    for falla in fallas {
        println!("{falla}");
    }
    println!("{} fallas de convenciones.", fallas.len());
    ExitCode::FAILURE
}
