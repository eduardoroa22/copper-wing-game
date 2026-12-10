use std::path::Path;

use crate::analizador::{Analisis, analizar};
use crate::lenguajes::lenguaje_de;

fn analizar_como(extension: &str, texto: &str) -> Analisis {
    let ruta = format!("archivo.{extension}");
    let lenguaje = lenguaje_de(Path::new(&ruta)).expect("lenguaje conocido");
    analizar(texto, lenguaje)
}

#[test]
fn detecta_comentario_de_linea_en_rust() {
    let analisis = analizar_como("rs", "let a = 1;\nlet b = 2; // nota");
    assert_eq!(analisis.lineas_con_comentario, vec![2]);
}

#[test]
fn detecta_comentario_de_bloque_y_documentacion() {
    let analisis = analizar_como("rs", "/* bloque */\n/// doc\nfn f() {}");
    assert_eq!(analisis.lineas_con_comentario, vec![1, 2]);
}

#[test]
fn ignora_barras_dentro_de_cadenas() {
    let analisis = analizar_como("rs", r#"let url = "https://ejemplo.com";"#);
    assert!(analisis.lineas_con_comentario.is_empty());
}

#[test]
fn distingue_caracteres_de_tiempos_de_vida() {
    let texto = r#"fn f<'a>(x: &'a str) -> char { '"' } // fin"#;
    let analisis = analizar_como("rs", texto);
    assert_eq!(analisis.lineas_con_comentario, vec![1]);
}

#[test]
fn ignora_cadenas_crudas() {
    let texto = "let x = r##\"a \"# // b\"##;";
    let analisis = analizar_como("rs", texto);
    assert!(analisis.lineas_con_comentario.is_empty());
}

#[test]
fn detecta_nombres_con_tildes() {
    let analisis = analizar_como("rs", "let danio = 1;\nlet daño = 2;");
    assert_eq!(analisis.lineas_con_no_ascii, vec![2]);
}

#[test]
fn permite_tildes_dentro_de_cadenas() {
    let analisis = analizar_como("rs", "let texto = \"cámara y daño\";");
    assert!(analisis.lineas_con_no_ascii.is_empty());
}

#[test]
fn detecta_almohadilla_en_toml() {
    let analisis = analizar_como("toml", "nombre = \"a#b\"\nversion = 1 # nota");
    assert_eq!(analisis.lineas_con_comentario, vec![2]);
}

#[test]
fn permite_shebang_en_scripts() {
    let analisis = analizar_como("sh", "#!/bin/sh\necho hola");
    assert!(analisis.lineas_con_comentario.is_empty());
}

#[test]
fn permite_atributos_internos_de_rust() {
    let analisis = analizar_como("rs", "#![allow(dead_code)]\nfn f() {}");
    assert!(analisis.lineas_con_comentario.is_empty());
}
