use glam::Vec2;

use super::compuerta::Ranura;
use super::contrato::ActoInterior;
use super::maquina::Incursion;
use super::rodillo::Barrido;

const LIMITE_SEGURO: Vec2 = Vec2::new(19.0, 11.5);
const DISTANCIA_AL_RODILLO: f32 = 9.5;
const RADIO_EN_EL_HUECO: f32 = 13.0;
const FRENTE: f32 = 1.0;

impl Incursion {
    pub fn punto_seguro(&self, yo: Vec2, alcance: f32, velocidad: f32) -> Option<Vec2> {
        match self.acto {
            ActoInterior::Conducto => {}
            ActoInterior::Fuga => return self.fuga.punto_seguro(yo, alcance),
            _ => return None,
        }
        let obstaculos = &self.obstaculos;
        let llegada = |z: f32| (-z / velocidad.max(1.0)).max(0.0);
        let delante = |z: f32| z > alcance && z < FRENTE;
        let compuertas = obstaculos
            .compuertas
            .iter()
            .filter(|pieza| delante(pieza.z))
            .map(|pieza| {
                let hueco = pieza.centro_del_hueco();
                let punto = match pieza.ranura() {
                    Ranura::Vertical => Vec2::new(hueco.x, yo.y),
                    Ranura::Horizontal => Vec2::new(yo.x, hueco.y),
                };
                (pieza.z, punto)
            });
        let rodillos = obstaculos
            .rodillos
            .iter()
            .filter(|pieza| delante(pieza.z))
            .map(|pieza| {
                let previsto = pieza.lugar_dentro_de(llegada(pieza.z));
                let punto = match pieza.barrido() {
                    Barrido::EnAltura => Vec2::new(yo.x, esquivar(previsto, yo.y, LIMITE_SEGURO.y)),
                    Barrido::EnAnchura => {
                        Vec2::new(esquivar(previsto, yo.x, LIMITE_SEGURO.x), yo.y)
                    }
                };
                (pieza.z, punto)
            });
        let engranajes = obstaculos
            .engranajes
            .iter()
            .filter(|pieza| delante(pieza.z))
            .map(|pieza| {
                let punto = if pieza.esta_atascado() {
                    yo.normalize_or(Vec2::X) * yo.length().max(RADIO_EN_EL_HUECO * 0.8)
                } else {
                    let angulo = pieza.angulo_del_hueco_dentro_de(llegada(pieza.z));
                    Vec2::from_angle(angulo) * RADIO_EN_EL_HUECO
                };
                (pieza.z, punto)
            });
        compuertas
            .chain(rodillos)
            .chain(engranajes)
            .max_by(|uno, otro| uno.0.total_cmp(&otro.0))
            .map(|(_, punto)| punto.clamp(-LIMITE_SEGURO, LIMITE_SEGURO))
    }

    pub fn engranaje_a_tiro_de_bomba(&self, desde: f32, hasta: f32) -> bool {
        self.acto == ActoInterior::Conducto
            && self
                .obstaculos
                .engranajes
                .iter()
                .any(|pieza| !pieza.esta_atascado() && pieza.z > desde && pieza.z < hasta)
    }
}

fn esquivar(peligro: f32, yo: f32, limite: f32) -> f32 {
    let opciones = [
        peligro - DISTANCIA_AL_RODILLO,
        peligro + DISTANCIA_AL_RODILLO,
    ]
    .map(|opcion| opcion.clamp(-limite, limite));
    let validas = opciones
        .into_iter()
        .filter(|opcion| (opcion - peligro).abs() >= DISTANCIA_AL_RODILLO * 0.8);
    validas
        .min_by(|uno, otro| (uno - yo).abs().total_cmp(&(otro - yo).abs()))
        .unwrap_or(opciones[0])
}
