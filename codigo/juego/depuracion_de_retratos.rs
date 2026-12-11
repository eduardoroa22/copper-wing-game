use super::gestos::Gesto;
use super::nivel::todas_las_frases;
use super::transmisiones::Transmisiones;

const VARIABLE_DEL_GESTO: &str = "COPPER_WING_GESTO";
const ESPERA_POR_DEFECTO: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GestoForzado {
    pub gesto: Gesto,
    pub segundos: f32,
}

pub fn leer_gesto(valor: &str) -> Option<GestoForzado> {
    let valor = valor.trim().to_ascii_lowercase();
    let mut partes = valor.split(':');
    let hablante = partes.next()?.trim();
    let nombre = partes.next()?.trim();
    let segundos = partes
        .next()
        .and_then(|segundos| segundos.trim().replace(',', ".").parse().ok())
        .unwrap_or(ESPERA_POR_DEFECTO);
    let gesto = Gesto::todos()
        .find(|gesto| gesto.nombre_del_hablante() == hablante && gesto.nombre() == nombre)?;
    Some(GestoForzado {
        gesto,
        segundos: f32::max(segundos, 0.0),
    })
}

pub fn frase_de_muestra(gesto: Gesto) -> &'static str {
    todas_las_frases()
        .find(|frase| frase.gesto == gesto)
        .map_or("…", |frase| frase.texto)
}

pub fn forzar_gesto(transmisiones: &mut Transmisiones, forzado: GestoForzado) {
    transmisiones.decir(forzado.gesto, frase_de_muestra(forzado.gesto));
    transmisiones.actualizar(forzado.segundos);
}

#[cfg(debug_assertions)]
pub fn gesto_de_depuracion() -> Option<GestoForzado> {
    leer_gesto(&std::env::var(VARIABLE_DEL_GESTO).ok()?)
}

#[cfg(not(debug_assertions))]
pub fn gesto_de_depuracion() -> Option<GestoForzado> {
    let _ = (VARIABLE_DEL_GESTO, leer_gesto(""));
    None
}

#[cfg(test)]
mod pruebas {
    use super::{GestoForzado, frase_de_muestra, leer_gesto};
    use crate::juego::gestos::{Gesto, GestoDeBrujula, GestoDeRo};

    #[test]
    fn se_lee_el_hablante_el_gesto_y_los_segundos_opcionales() {
        assert_eq!(
            leer_gesto(" Ro:Decidida "),
            Some(GestoForzado {
                gesto: Gesto::Ro(GestoDeRo::Decidida),
                segundos: 0.5,
            })
        );
        assert_eq!(
            leer_gesto("brujula:verde:0,05"),
            Some(GestoForzado {
                gesto: Gesto::Brujula(GestoDeBrujula::Verde),
                segundos: 0.05,
            })
        );
        assert_eq!(leer_gesto("ro:verde"), None);
        assert_eq!(leer_gesto("ro"), None);
    }

    #[test]
    fn la_frase_de_muestra_es_del_guion() {
        assert_eq!(frase_de_muestra(Gesto::Ro(GestoDeRo::Alerta)), "La veo.");
    }
}
