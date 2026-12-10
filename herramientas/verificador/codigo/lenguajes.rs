use std::path::Path;

pub struct Lenguaje {
    pub marcadores_de_linea: &'static [&'static str],
    pub bloque: Option<(&'static str, &'static str)>,
    pub comillas: &'static [char],
    pub admite_caracteres: bool,
    pub admite_cadenas_crudas: bool,
    pub exige_ascii: bool,
}

const RUST: Lenguaje = Lenguaje {
    marcadores_de_linea: &["//"],
    bloque: Some(("/*", "*/")),
    comillas: &['"'],
    admite_caracteres: true,
    admite_cadenas_crudas: true,
    exige_ascii: true,
};

const SOMBREADOR: Lenguaje = Lenguaje {
    marcadores_de_linea: &["//"],
    bloque: Some(("/*", "*/")),
    comillas: &[],
    admite_caracteres: false,
    admite_cadenas_crudas: false,
    exige_ascii: true,
};

const FAMILIA_C: Lenguaje = Lenguaje {
    marcadores_de_linea: &["//"],
    bloque: Some(("/*", "*/")),
    comillas: &['"', '\'', '`'],
    admite_caracteres: false,
    admite_cadenas_crudas: false,
    exige_ascii: true,
};

const CONFIGURACION: Lenguaje = Lenguaje {
    marcadores_de_linea: &["#"],
    bloque: None,
    comillas: &['"', '\''],
    admite_caracteres: false,
    admite_cadenas_crudas: false,
    exige_ascii: false,
};

const POWERSHELL: Lenguaje = Lenguaje {
    marcadores_de_linea: &["#"],
    bloque: Some(("<#", "#>")),
    comillas: &['"', '\''],
    admite_caracteres: false,
    admite_cadenas_crudas: false,
    exige_ascii: false,
};

const MARCADO: Lenguaje = Lenguaje {
    marcadores_de_linea: &[],
    bloque: Some(("<!--", "-->")),
    comillas: &[],
    admite_caracteres: false,
    admite_cadenas_crudas: false,
    exige_ascii: false,
};

pub fn lenguaje_de(ruta: &Path) -> Option<&'static Lenguaje> {
    let extension = ruta.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "rs" => Some(&RUST),
        "wgsl" | "glsl" | "hlsl" | "vert" | "frag" | "comp" => Some(&SOMBREADOR),
        "js" | "ts" | "kt" | "java" | "c" | "h" | "cpp" | "hpp" | "cs" => Some(&FAMILIA_C),
        "toml" | "sh" | "bash" | "yml" | "yaml" | "py" => Some(&CONFIGURACION),
        "ps1" | "psm1" => Some(&POWERSHELL),
        "html" | "xml" | "svg" => Some(&MARCADO),
        _ => None,
    }
}
