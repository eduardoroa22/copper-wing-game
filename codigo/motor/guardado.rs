use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::utilidades::Resultado;

const CARPETA_DEL_JUEGO: &str = "CopperWing";

fn carpeta_de_datos() -> Option<PathBuf> {
    let base = env::var_os("APPDATA")
        .or_else(|| env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|casa| PathBuf::from(casa).join(".local/share")))?;
    Some(base.join(CARPETA_DEL_JUEGO))
}

pub fn leer_numero(nombre: &str) -> Option<u32> {
    leer_numero_en(&carpeta_de_datos()?, nombre)
}

pub fn leer_texto(nombre: &str) -> Option<String> {
    fs::read_to_string(carpeta_de_datos()?.join(nombre)).ok()
}

pub fn guardar_texto(nombre: &str, texto: &str) -> Resultado<()> {
    let carpeta = carpeta_de_datos().ok_or("no hay carpeta de datos del usuario")?;
    fs::create_dir_all(&carpeta)?;
    fs::write(carpeta.join(nombre), texto)?;
    Ok(())
}

pub fn guardar_numero(nombre: &str, valor: u32) -> Resultado<()> {
    let carpeta = carpeta_de_datos().ok_or("no hay carpeta de datos del usuario")?;
    guardar_numero_en(&carpeta, nombre, valor)
}

fn leer_numero_en(carpeta: &Path, nombre: &str) -> Option<u32> {
    fs::read_to_string(carpeta.join(nombre))
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn guardar_numero_en(carpeta: &Path, nombre: &str, valor: u32) -> Resultado<()> {
    fs::create_dir_all(carpeta)?;
    fs::write(carpeta.join(nombre), valor.to_string())?;
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::{guardar_numero_en, leer_numero_en};
    use std::env;
    use std::fs;

    #[test]
    fn lo_guardado_se_vuelve_a_leer_y_lo_ausente_no_existe() {
        let carpeta = env::temp_dir().join(format!("copper_wing_prueba_{}", std::process::id()));
        assert_eq!(leer_numero_en(&carpeta, "mejor.txt"), None);
        assert!(guardar_numero_en(&carpeta, "mejor.txt", 4321).is_ok());
        assert_eq!(leer_numero_en(&carpeta, "mejor.txt"), Some(4321));
        assert!(fs::remove_dir_all(&carpeta).is_ok());
    }
}
