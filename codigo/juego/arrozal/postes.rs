use glam::{Mat4, Vec2, Vec3};

use super::NIVEL_DEL_AGUA;
use crate::utilidades::Azar;

const PRIMERA_HILERA: f32 = -420.0;
const ENTRADA: f32 = -560.0;
const SEPARACION: f32 = 118.0;
const LIMITE_TRASERO: f32 = 20.0;
const POSTES_POR_HILERA: usize = 3;
const ANCHO_DEL_REPARTO: f32 = 20.0;
const VAIVEN: f32 = 7.0;
pub const ALTO_DEL_POSTE: f32 = 11.0;
const RADIO_DEL_POSTE: f32 = 0.7;
const FONDO_DEL_CHOQUE: f32 = 2.0;
const HOLGURA_DEL_ROCE: f32 = 2.2;
const SEMILLA: u32 = 3377;

struct Poste {
    lugar: Vec2,
    giro: f32,
    ya_golpeo: bool,
}

pub struct Postes {
    lista: Vec<Poste>,
    azar: Azar,
    frente: f32,
}

impl Default for Postes {
    fn default() -> Self {
        Self {
            lista: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            frente: PRIMERA_HILERA,
        }
    }
}

impl Postes {
    pub fn actualizar(
        &mut self,
        nave: Vec2,
        velocidad_de_avance: f32,
        delta: f32,
        hay_campo: bool,
    ) -> bool {
        let paso = velocidad_de_avance * delta;
        let mut rozado = false;
        for poste in &mut self.lista {
            let antes = poste.lugar.y;
            poste.lugar.y += paso;
            let lo_cruza = antes < 0.0 && poste.lugar.y >= 0.0;
            let distancia = (poste.lugar.x - nave.x).abs();
            let cerca = distancia < RADIO_DEL_POSTE + HOLGURA_DEL_ROCE;
            rozado |= lo_cruza && cerca && !poste.ya_golpeo && esta_a_su_altura(nave.y);
        }
        self.lista.retain(|poste| poste.lugar.y <= LIMITE_TRASERO);
        self.frente += paso;
        while self.frente >= ENTRADA {
            if hay_campo {
                self.plantar_una_hilera();
            }
            self.frente -= SEPARACION;
        }
        rozado
    }

    pub fn arrancar(&mut self) {
        self.lista.clear();
    }

    pub fn chocar_con(&mut self, nave: Vec2, radio: f32) -> Option<Vec3> {
        if !esta_a_su_altura(nave.y) {
            return None;
        }
        let poste = self.lista.iter_mut().find(|poste| {
            !poste.ya_golpeo
                && poste.lugar.y.abs() <= FONDO_DEL_CHOQUE
                && (poste.lugar.x - nave.x).abs() <= radio + RADIO_DEL_POSTE
        })?;
        poste.ya_golpeo = true;
        let lado = if nave.x < poste.lugar.x { -1.0 } else { 1.0 };
        Some(Vec3::new(lado, 0.35, 0.0))
    }

    pub fn formas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lista.iter().map(|poste| {
            Mat4::from_translation(Vec3::new(poste.lugar.x, NIVEL_DEL_AGUA, poste.lugar.y))
                * Mat4::from_rotation_y(poste.giro)
        })
    }

    pub fn faroles(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.lista.iter().map(|poste| {
            Vec3::new(
                poste.lugar.x,
                NIVEL_DEL_AGUA + ALTO_DEL_POSTE,
                poste.lugar.y,
            )
        })
    }

    fn plantar_una_hilera(&mut self) {
        for puesto in 0..POSTES_POR_HILERA {
            let centro = (puesto as f32 - 1.0) * ANCHO_DEL_REPARTO;
            let x = centro + self.azar.entre(-VAIVEN, VAIVEN);
            let z = self.frente + self.azar.entre(-9.0, 9.0);
            self.lista.push(Poste {
                lugar: Vec2::new(x, z),
                giro: self.azar.entre(0.0, 6.2),
                ya_golpeo: false,
            });
        }
    }

    #[cfg(test)]
    pub fn puestos(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.lista.iter().map(|poste| poste.lugar)
    }

    #[cfg(test)]
    pub fn mas_cercano(&self) -> Option<Vec2> {
        self.lista
            .iter()
            .map(|poste| poste.lugar)
            .filter(|lugar| lugar.y < -4.0)
            .max_by(|uno, otro| uno.y.total_cmp(&otro.y))
    }
}

fn esta_a_su_altura(altura: f32) -> bool {
    altura <= NIVEL_DEL_AGUA + ALTO_DEL_POSTE
}
