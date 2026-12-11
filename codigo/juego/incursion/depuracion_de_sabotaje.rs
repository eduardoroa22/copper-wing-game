#[cfg(debug_assertions)]
fn activa(variable: &str) -> bool {
    std::env::var_os(variable).is_some()
}

#[cfg(not(debug_assertions))]
fn activa(_variable: &str) -> bool {
    false
}

pub fn trabar_engranajes() -> bool {
    activa("COPPER_WING_TRABAR_ENGRANAJES")
}

pub fn romper_un_regulador() -> bool {
    activa("COPPER_WING_ROMPER_REGULADOR")
}
