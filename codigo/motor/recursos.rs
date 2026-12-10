use std::path::PathBuf;

const CARPETA_DE_MODELOS: &str = "recursos/modelos";

pub fn ruta_de_modelo(nombre: &str) -> PathBuf {
    let relativa = PathBuf::from(CARPETA_DE_MODELOS).join(nombre);
    if relativa.exists() {
        relativa
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relativa)
    }
}
