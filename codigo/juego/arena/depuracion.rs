const VARIABLE_DE_INICIO: &str = "COPPER_WING_ARENA";
const VALOR_DE_LA_SALIDA: &str = "salida";
const VALOR_DEL_RESCATE: &str = "rescate";
const VALOR_DE_LA_ESCOLTA: &str = "escolta";
const VALOR_DE_LA_FLOTILLA: &str = "flotilla";
const VALOR_DE_LAS_MINAS: &str = "minas";
const VALOR_DEL_TAMBOR: &str = "tambor";
const VALOR_DE_LA_NODRIZA: &str = "nodriza";
const VALOR_DEL_AGUA: &str = "agua";
const VALOR_DE_LAS_ESCLUSAS: &str = "esclusas";
const VALOR_DE_LAS_BOMBAS: &str = "bombas";
const VALOR_DE_LA_DRENADORA: &str = "drenadora";
const VALOR_DE_LAS_PATAS: &str = "patas";
const VALOR_DEL_DEPOSITO: &str = "deposito";
const VALOR_DEL_TRILLADOR: &str = "trillador";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InicioDeArena {
    Riel,
    Trillador,
    Nodriza,
    Tambor,
    Flotilla,
    Rescate,
    Escolta,
    Minas,
    Salida,
    Agua,
    Esclusas,
    Bombas,
    Drenadora,
    Patas,
    Deposito,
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
    match valor {
        VALOR_DE_LA_SALIDA => InicioDeArena::Salida,
        VALOR_DEL_TRILLADOR => InicioDeArena::Trillador,
        VALOR_DE_LA_NODRIZA => InicioDeArena::Nodriza,
        VALOR_DEL_TAMBOR => InicioDeArena::Tambor,
        VALOR_DEL_RESCATE => InicioDeArena::Rescate,
        VALOR_DE_LAS_MINAS => InicioDeArena::Minas,
        VALOR_DE_LA_FLOTILLA => InicioDeArena::Flotilla,
        VALOR_DE_LA_ESCOLTA => InicioDeArena::Escolta,
        VALOR_DEL_AGUA => InicioDeArena::Agua,
        VALOR_DE_LAS_ESCLUSAS => InicioDeArena::Esclusas,
        VALOR_DE_LA_DRENADORA => InicioDeArena::Drenadora,
        VALOR_DE_LAS_PATAS => InicioDeArena::Patas,
        VALOR_DEL_DEPOSITO => InicioDeArena::Deposito,
        VALOR_DE_LAS_BOMBAS => InicioDeArena::Bombas,
        _ => InicioDeArena::Riel,
    }
}
