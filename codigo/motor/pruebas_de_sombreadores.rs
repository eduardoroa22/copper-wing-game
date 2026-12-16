use wgpu::naga;

use super::super::capa_de_agua::SOMBREADOR_DEL_AGUA;
use super::super::capa_de_brillo::{
    SOMBREADOR_DE_EXTRACCION, SOMBREADOR_HORIZONTAL, SOMBREADOR_VERTICAL,
};
use super::super::tuberias_de_efectos::{SOMBREADOR_DE_CINTAS, SOMBREADOR_DE_PLUMAS};

use super::{
    SOMBREADOR_DE_ANIMADOS, SOMBREADOR_DE_CIELO, SOMBREADOR_DE_ILUSTRACIONES,
    SOMBREADOR_DE_INTERFAZ, SOMBREADOR_DE_MODELOS, SOMBREADOR_DE_REESCALADO,
    SOMBREADOR_DE_RESPLANDOR, SOMBREADOR_DE_TEXTO, SOMBREADOR_DEL_ASTRO,
};

const SOMBREADORES: [(&str, &str); 15] = [
    ("agua", SOMBREADOR_DEL_AGUA),
    ("plumas", SOMBREADOR_DE_PLUMAS),
    ("cintas", SOMBREADOR_DE_CINTAS),
    ("modelos", SOMBREADOR_DE_MODELOS),
    ("animados", SOMBREADOR_DE_ANIMADOS),
    ("cielo", SOMBREADOR_DE_CIELO),
    ("interfaz", SOMBREADOR_DE_INTERFAZ),
    ("texto", SOMBREADOR_DE_TEXTO),
    ("resplandor", SOMBREADOR_DE_RESPLANDOR),
    ("reescalado", SOMBREADOR_DE_REESCALADO),
    ("ilustraciones", SOMBREADOR_DE_ILUSTRACIONES),
    ("astro", SOMBREADOR_DEL_ASTRO),
    ("extraccion", SOMBREADOR_DE_EXTRACCION),
    ("horizontal", SOMBREADOR_HORIZONTAL),
    ("vertical", SOMBREADOR_VERTICAL),
];

fn validar(codigo: &str) -> Result<(), String> {
    let modulo =
        naga::front::wgsl::parse_str(codigo).map_err(|error| error.emit_to_string(codigo))?;
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::default(),
    )
    .validate(&modulo)
    .map(|_| ())
    .map_err(|error| error.emit_to_string(codigo))
}

#[test]
fn todos_los_sombreadores_compilan_y_validan() {
    let fallos: Vec<String> = SOMBREADORES
        .iter()
        .filter_map(|(nombre, codigo)| {
            validar(codigo)
                .err()
                .map(|error| format!("{nombre}: {error}"))
        })
        .collect();
    assert!(fallos.is_empty(), "{}", fallos.join("\n"));
}

#[test]
fn un_nombre_repetido_entre_archivos_concatenados_falla() {
    let repetido = format!(
        "{SOMBREADOR_DE_INTERFAZ}\nfn encimar(a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {{ return a; }}\n"
    );
    assert!(validar(&repetido).is_err());
}
