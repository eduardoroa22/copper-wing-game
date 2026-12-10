use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const CARPETAS_IGNORADAS: &[&str] = &[
    "target",
    ".git",
    ".claude",
    ".agent",
    ".agents",
    "node_modules",
];

pub fn listar_archivos(raiz: &Path) -> io::Result<Vec<PathBuf>> {
    let mut archivos = Vec::new();
    recorrer(raiz, &mut archivos)?;
    archivos.sort();
    Ok(archivos)
}

fn recorrer(carpeta: &Path, archivos: &mut Vec<PathBuf>) -> io::Result<()> {
    for entrada in fs::read_dir(carpeta)? {
        let ruta = entrada?.path();
        if !ruta.is_dir() {
            archivos.push(ruta);
        } else if !es_carpeta_ignorada(&ruta) {
            recorrer(&ruta, archivos)?;
        }
    }
    Ok(())
}

fn es_carpeta_ignorada(ruta: &Path) -> bool {
    ruta.file_name()
        .and_then(|nombre| nombre.to_str())
        .is_some_and(|nombre| CARPETAS_IGNORADAS.contains(&nombre))
}
