use crate::lector::Lector;
use crate::lenguajes::Lenguaje;

#[derive(Default)]
pub struct Analisis {
    pub lineas_con_comentario: Vec<usize>,
    pub lineas_con_no_ascii: Vec<usize>,
}

pub fn analizar(texto: &str, lenguaje: &Lenguaje) -> Analisis {
    let mut lector = Lector::nuevo(texto);
    let mut analisis = Analisis::default();
    if lector.empieza_con("#!") && !lector.empieza_con("#![") {
        lector.avanzar_hasta_fin_de_linea();
    }
    while let Some(caracter) = lector.actual() {
        if let Some(cierre) = buscar_inicio_de_comentario(&lector, lenguaje) {
            registrar_linea(&mut analisis.lineas_con_comentario, lector.linea());
            saltar_comentario(&mut lector, cierre);
        } else if let Some(cadena_cruda) = medir_cadena_cruda(&lector, lenguaje) {
            saltar_cadena_cruda(&mut lector, cadena_cruda);
        } else if lenguaje.admite_caracteres && caracter == '\'' {
            saltar_caracter_o_vida(&mut lector);
        } else if lenguaje.comillas.contains(&caracter) {
            saltar_cadena(&mut lector, caracter);
        } else {
            if lenguaje.exige_ascii && !caracter.is_ascii() {
                registrar_linea(&mut analisis.lineas_con_no_ascii, lector.linea());
            }
            lector.avanzar(1);
        }
    }
    analisis
}

fn registrar_linea(lineas: &mut Vec<usize>, linea: usize) {
    if lineas.last() != Some(&linea) {
        lineas.push(linea);
    }
}

enum Cierre {
    FinDeLinea,
    Marcador(&'static str, &'static str),
}

fn buscar_inicio_de_comentario(lector: &Lector, lenguaje: &Lenguaje) -> Option<Cierre> {
    if lenguaje
        .marcadores_de_linea
        .iter()
        .any(|marcador| lector.empieza_con(marcador))
    {
        return Some(Cierre::FinDeLinea);
    }
    let (inicio, fin) = lenguaje.bloque?;
    lector
        .empieza_con(inicio)
        .then_some(Cierre::Marcador(inicio, fin))
}

fn saltar_comentario(lector: &mut Lector, cierre: Cierre) {
    match cierre {
        Cierre::FinDeLinea => lector.avanzar_hasta_fin_de_linea(),
        Cierre::Marcador(inicio, fin) => {
            lector.avanzar(inicio.chars().count());
            lector.avanzar_hasta_incluir(fin);
        }
    }
}

struct CadenaCruda {
    prefijo: usize,
    almohadillas: usize,
}

fn medir_cadena_cruda(lector: &Lector, lenguaje: &Lenguaje) -> Option<CadenaCruda> {
    if !lenguaje.admite_cadenas_crudas || lector.ver_anterior().is_some_and(es_parte_de_nombre) {
        return None;
    }
    let prefijo = if lector.empieza_con("br") {
        2
    } else if lector.actual() == Some('r') {
        1
    } else {
        return None;
    };
    let mut almohadillas = 0;
    while lector.ver(prefijo + almohadillas) == Some('#') {
        almohadillas += 1;
    }
    (lector.ver(prefijo + almohadillas) == Some('"')).then_some(CadenaCruda {
        prefijo,
        almohadillas,
    })
}

fn saltar_cadena_cruda(lector: &mut Lector, cadena: CadenaCruda) {
    lector.avanzar(cadena.prefijo + cadena.almohadillas + 1);
    let cierre = format!("\"{}", "#".repeat(cadena.almohadillas));
    lector.avanzar_hasta_incluir(&cierre);
}

fn saltar_caracter_o_vida(lector: &mut Lector) {
    if lector.ver(1) == Some('\\') {
        lector.avanzar(2);
        lector.avanzar_hasta_incluir("'");
    } else if lector.ver(2) == Some('\'') {
        lector.avanzar(3);
    } else {
        lector.avanzar(1);
    }
}

fn saltar_cadena(lector: &mut Lector, comilla: char) {
    lector.avanzar(1);
    while let Some(caracter) = lector.actual() {
        if caracter == '\\' {
            lector.avanzar(2);
        } else {
            lector.avanzar(1);
            if caracter == comilla {
                return;
            }
        }
    }
}

fn es_parte_de_nombre(caracter: char) -> bool {
    caracter.is_alphanumeric() || caracter == '_'
}
