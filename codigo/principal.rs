mod juego;
mod motor;
mod utilidades;

use juego::AlaDeCobre;
use utilidades::Resultado;

const TITULO_DE_LA_VENTANA: &str = "Ala de Cobre - Prototipo 15";

fn main() -> Resultado<()> {
    motor::ejecutar::<AlaDeCobre>(TITULO_DE_LA_VENTANA)
}
