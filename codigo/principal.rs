#![cfg_attr(
    all(windows, not(debug_assertions), not(test)),
    windows_subsystem = "windows"
)]

mod juego;
mod motor;
mod utilidades;

use std::process::ExitCode;

use juego::AlaDeCobre;

const TITULO_DE_LA_VENTANA: &str = "Ala de Cobre";

fn main() -> ExitCode {
    match motor::ejecutar::<AlaDeCobre>(TITULO_DE_LA_VENTANA) {
        Ok(()) => ExitCode::SUCCESS,
        Err(fallo) => {
            motor::avisar_de_fallo(TITULO_DE_LA_VENTANA, fallo.as_ref());
            ExitCode::FAILURE
        }
    }
}
