use super::contrato::ActoInterior;

const VARIABLE_DE_INICIO: &str = "COPPER_WING_INCURSION_DESDE";
const VARIABLE_DE_PAUSA: &str = "COPPER_WING_INCURSION_QUIETA";

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct InicioDeDepuracion {
    pub acto: ActoInterior,
    pub segundos: f32,
    pub quieta: bool,
}

pub fn leer_inicio(valor: &str, quieta: bool) -> Option<InicioDeDepuracion> {
    let (nombre, segundos) = valor.split_once(':').unwrap_or((valor, "0"));
    let acto = match nombre.trim().to_ascii_lowercase().as_str() {
        "succion" => ActoInterior::Succion,
        "conducto" => ActoInterior::Conducto,
        "camara" => ActoInterior::Camara,
        "fuga" => ActoInterior::Fuga,
        _ => return None,
    };
    let segundos = segundos.trim().replace(',', ".").parse().unwrap_or(0.0);
    Some(InicioDeDepuracion {
        acto,
        segundos: f32::max(segundos, 0.0),
        quieta,
    })
}

#[cfg(debug_assertions)]
pub fn inicio_de_depuracion() -> Option<InicioDeDepuracion> {
    let valor = std::env::var(VARIABLE_DE_INICIO).ok()?;
    leer_inicio(&valor, std::env::var_os(VARIABLE_DE_PAUSA).is_some())
}

#[cfg(not(debug_assertions))]
pub fn inicio_de_depuracion() -> Option<InicioDeDepuracion> {
    let _ = (
        VARIABLE_DE_INICIO,
        VARIABLE_DE_PAUSA,
        leer_inicio("", false),
    );
    None
}

#[cfg(test)]
mod pruebas {
    use super::{InicioDeDepuracion, leer_inicio};
    use crate::juego::incursion::ActoInterior;

    #[test]
    fn se_lee_el_acto_y_los_segundos_opcionales() {
        assert_eq!(
            leer_inicio("fuga:8,5", true),
            Some(InicioDeDepuracion {
                acto: ActoInterior::Fuga,
                segundos: 8.5,
                quieta: true,
            })
        );
        assert_eq!(
            leer_inicio(" Conducto ", false).map(|inicio| inicio.acto),
            Some(ActoInterior::Conducto)
        );
        assert_eq!(leer_inicio("horno", false), None);
    }
}
