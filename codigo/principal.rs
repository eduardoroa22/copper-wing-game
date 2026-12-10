mod juego;
mod motor;
mod utilidades;

use juego::Partida;
use utilidades::Resultado;

const TITULO_DE_LA_VENTANA: &str = "Ala de Cobre - Prototipo 2";

fn main() -> Resultado<()> {
    motor::ejecutar::<Partida>(TITULO_DE_LA_VENTANA)
}
