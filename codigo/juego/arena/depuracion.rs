const VARIABLE_DE_INICIO: &str = "COPPER_WING_ARENA";
const VALOR_DE_LA_SALIDA: &str = "salida";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InicioDeArena {
    Riel,
    Salida,
}

#[cfg(debug_assertions)]
pub fn inicio_en_la_arena() -> Option<InicioDeArena> {
    std::env::var(VARIABLE_DE_INICIO)
        .ok()
        .map(|valor| inicio_desde(&valor))
}

#[cfg(not(debug_assertions))]
pub fn inicio_en_la_arena() -> Option<InicioDeArena> {
    let _ = (VARIABLE_DE_INICIO, inicio_desde);
    None
}

fn inicio_desde(valor: &str) -> InicioDeArena {
    if valor == VALOR_DE_LA_SALIDA {
        InicioDeArena::Salida
    } else {
        InicioDeArena::Riel
    }
}
