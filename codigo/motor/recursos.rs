use std::path::PathBuf;

const CARPETA_DE_ICONOS: &str = "recursos/iconos";
const CARPETA_DE_MODELOS: &str = "recursos/modelos";
const CARPETA_DE_MUSICA: &str = "recursos/musica";
const CARPETA_DE_SONIDOS: &str = "recursos/sonidos";
const CARPETA_DE_TEXTURAS: &str = "recursos/texturas";

pub fn ruta_de_modelo(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_MODELOS, nombre)
}

pub fn ruta_de_musica(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_MUSICA, nombre)
}

pub fn ruta_de_sonido(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_SONIDOS, nombre)
}

pub fn ruta_de_textura(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_TEXTURAS, nombre)
}

pub fn ruta_de_icono(nombre: &str) -> PathBuf {
    ruta_de_recurso(CARPETA_DE_ICONOS, nombre)
}

fn ruta_de_recurso(carpeta: &str, nombre: &str) -> PathBuf {
    let relativa = PathBuf::from(carpeta).join(nombre);
    raices()
        .into_iter()
        .map(|raiz| raiz.join(&relativa))
        .find(|ruta| ruta.exists())
        .unwrap_or(relativa)
}

fn raices() -> Vec<PathBuf> {
    let mut raices: Vec<PathBuf> = std::env::current_exe()
        .ok()
        .and_then(|ejecutable| ejecutable.parent().map(PathBuf::from))
        .into_iter()
        .collect();
    raices.push(PathBuf::new());
    #[cfg(debug_assertions)]
    raices.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    raices
}

#[cfg(test)]
mod pruebas {
    use super::{ruta_de_modelo, ruta_de_textura};

    #[test]
    fn encuentra_los_recursos_del_juego_y_tolera_los_ausentes() {
        assert!(ruta_de_modelo("nave_cobre.glb").exists());
        assert!(!ruta_de_textura("no_existe.png").exists());
    }
}
