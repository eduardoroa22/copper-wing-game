use std::fmt;
use std::path::{Path, PathBuf};

pub struct Falla {
    ruta: PathBuf,
    linea: Option<usize>,
    motivo: String,
}

impl Falla {
    pub fn nueva(ruta: &Path, linea: Option<usize>, motivo: impl Into<String>) -> Self {
        Self {
            ruta: ruta.to_path_buf(),
            linea,
            motivo: motivo.into(),
        }
    }
}

impl fmt::Display for Falla {
    fn fmt(&self, formateador: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.linea {
            Some(linea) => write!(
                formateador,
                "{}:{}: {}",
                self.ruta.display(),
                linea,
                self.motivo
            ),
            None => write!(formateador, "{}: {}", self.ruta.display(), self.motivo),
        }
    }
}
