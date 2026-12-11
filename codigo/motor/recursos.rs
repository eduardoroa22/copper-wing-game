use std::path::PathBuf;

const CARPETA_DE_MODELOS: &str = "recursos/modelos";
const CARPETA_DE_MUSICA: &str = "recursos/musica";
const CARPETA_DE_TEXTURAS: &str = "recursos/texturas";

pub fn ruta_de_modelo(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_MODELOS, nombre)
}

pub fn ruta_de_musica(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_MUSICA, nombre)
}

pub fn ruta_de_textura(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_TEXTURAS, nombre)
}

fn ruta_de_recurso(carpeta: &str, nombre: &str) -> PathBuf {
    let relativa = PathBuf::from(carpeta).join(nombre);
    if relativa.exists() {
        relativa
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relativa)
    }
}
