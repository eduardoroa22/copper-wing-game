use glam::{Vec2, Vec3};

use super::curva::{Recorrido, Tramo};

const APERTURA_TRAS_LA_PASADA: f32 = 9.0;
const DIAMETRO_DE_LA_VUELTA: f32 = 26.0;
const BRAZO_DE_LA_VUELTA: f32 = 0.66;
const EMPUJE_INICIAL: f32 = 0.45;
const FRENADA_FINAL: f32 = 0.12;
const ENTRADA_ABIERTA: f32 = 1.25;
const CAIDA_DE_LA_SUELTA: f32 = 14.0;
const LLEGADA_DE_LA_SUELTA: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lado {
    Izquierda,
    Derecha,
    Arriba,
    Abajo,
}

impl Lado {
    pub fn direccion(self) -> Vec2 {
        match self {
            Self::Izquierda => Vec2::NEG_X,
            Self::Derecha => Vec2::X,
            Self::Arriba => Vec2::Y,
            Self::Abajo => Vec2::NEG_Y,
        }
    }

    pub fn contrario(self) -> Self {
        match self {
            Self::Izquierda => Self::Derecha,
            Self::Derecha => Self::Izquierda,
            Self::Arriba => Self::Abajo,
            Self::Abajo => Self::Arriba,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cruce {
    pub desde: Vec2,
    pub hasta: Vec2,
    pub comba: Vec2,
    pub duracion: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Maniobra {
    DesdeAtras { lado: Lado, junto_a_la_pared: bool },
    Cruce(Cruce),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Adelantamiento {
    pub lado: Lado,
    pub entrada: f32,
    pub giro: f32,
    pub holgura: f32,
    pub rapidez: f32,
    pub ataque: Vec3,
}

pub fn adelantar_y_volver(plan: &Adelantamiento) -> Recorrido {
    let lado = plan.lado.direccion();
    let recorrido = plan.entrada - plan.giro;
    let abierto = lado * (plan.holgura + APERTURA_TRAS_LA_PASADA);
    let giro = abierto.extend(plan.giro);
    let pasada = Tramo::nuevo(
        [
            (lado * plan.holgura * ENTRADA_ABIERTA).extend(plan.entrada),
            (lado * plan.holgura).extend(plan.entrada - recorrido * EMPUJE_INICIAL),
            abierto.extend(plan.giro + recorrido * FRENADA_FINAL),
            giro,
        ],
        recorrido / plan.rapidez,
    );
    let rapidez_al_girar = 3.0 * recorrido * FRENADA_FINAL / pasada.duracion;
    let vuelto = (abierto + Vec2::X * sentido_de_la_vuelta(plan, abierto)).extend(plan.giro);
    let brazo = Vec3::NEG_Z * DIAMETRO_DE_LA_VUELTA * BRAZO_DE_LA_VUELTA;
    let vuelta = Tramo::nuevo(
        [giro, giro + brazo, vuelto + brazo, vuelto],
        3.0 * brazo.length() / rapidez_al_girar,
    );
    let regreso = plan.ataque.z - plan.giro;
    let regreso = Tramo::nuevo(
        [vuelto, vuelto - brazo, plan.ataque + brazo, plan.ataque],
        (regreso + 2.0 * brazo.length()) / (2.0 * rapidez_al_girar),
    )
    .peligroso();
    Recorrido::nuevo(vec![pasada, vuelta, regreso])
}

fn sentido_de_la_vuelta(plan: &Adelantamiento, abierto: Vec2) -> f32 {
    let horizontal = plan.lado.direccion().x;
    if horizontal != 0.0 {
        return -horizontal * DIAMETRO_DE_LA_VUELTA;
    }
    let hacia_el_ataque = plan.ataque.x - abierto.x;
    DIAMETRO_DE_LA_VUELTA * if hacia_el_ataque < 0.0 { -1.0 } else { 1.0 }
}

pub fn cruzar(cruce: &Cruce, profundidad: f32) -> Recorrido {
    let inicio = cruce.desde.extend(profundidad);
    let fin = cruce.hasta.extend(profundidad);
    let comba = cruce.comba.extend(0.0);
    let tercio = (fin - inicio) / 3.0;
    Recorrido::nuevo(vec![Tramo::nuevo(
        [inicio, inicio + tercio + comba, fin - tercio + comba, fin],
        cruce.duracion,
    )])
}

pub fn pasar_de_largo(
    lado: Lado,
    holgura: f32,
    entrada: f32,
    salida: f32,
    rapidez: f32,
) -> Recorrido {
    let lateral = lado.direccion() * holgura;
    let inicio = lateral.extend(entrada);
    let fin = lateral.extend(salida);
    let tercio = (fin - inicio) / 3.0;
    Recorrido::nuevo(vec![Tramo::nuevo(
        [inicio, inicio + tercio, fin - tercio, fin],
        (entrada - salida).abs() / rapidez,
    )])
}

pub fn soltar_hacia(desde: Vec3, hasta: Vec3, duracion: f32) -> Recorrido {
    Recorrido::nuevo(vec![
        Tramo::nuevo(
            [
                desde,
                desde + Vec3::NEG_Y * CAIDA_DE_LA_SUELTA,
                hasta + Vec3::NEG_Z * LLEGADA_DE_LA_SUELTA,
                hasta,
            ],
            duracion,
        )
        .peligroso(),
    ])
}

pub fn retirarse(desde: Vec3, salida: Vec3, duracion: f32) -> Recorrido {
    let subida = Vec3::new(0.0, salida.y - desde.y, 0.0) * 0.5;
    Recorrido::nuevo(vec![Tramo::nuevo(
        [
            desde,
            desde + subida,
            salida - (salida - desde) * 0.3,
            salida,
        ],
        duracion,
    )])
}
