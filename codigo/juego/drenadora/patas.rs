use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use super::medidas::{ANCLAJES, Postura};
use crate::juego::piezas::{DURACION_DEL_DESTELLO, apagar_destello};
use crate::utilidades::factor_de_suavizado;

pub const VIDA_DE_UNA_RODILLA: u32 = 19;
pub const RADIO_DE_LA_RODILLA: f32 = 6.0;
const MUSLO: f32 = 27.0;
const CANILLA: f32 = 31.0;
const SEPARACION_DE_LOS_PIES: Vec2 = Vec2::new(33.0, 33.0);
const VAIVEN_DEL_PASO: f32 = 9.0;
const ALTURA_DEL_PASO: f32 = 15.0;
const DURACION_DEL_PASO: f32 = 1.25;
const PARTE_EN_EL_AIRE: f32 = 0.62;
const HUNDIMIENTO_DEL_PIE: f32 = 2.0;
const MEDIO_GROSOR: f32 = 3.4;
const ORDEN: [usize; 4] = [0, 3, 1, 2];

pub struct Pata {
    pub vida: u32,
    pub destello: f32,
    pub pie: Vec3,
    puesto: usize,
    marca: Option<f32>,
}

pub struct Patas {
    pub lista: [Pata; 4],
    reloj: f32,
    pasos: usize,
}

pub struct Huesos {
    pub cadera: Vec3,
    pub rodilla: Vec3,
    pub pie: Vec3,
}

impl Pata {
    pub fn esta_rota(&self) -> bool {
        self.vida == 0
    }

    fn lado(&self) -> f32 {
        ANCLAJES[self.puesto].x.signum()
    }

    fn reposo(&self, postura: &Postura, nivel: f32) -> Vec3 {
        let hacia_el_frente = ANCLAJES[self.puesto].z.signum();
        let x = self
            .marca
            .unwrap_or(postura.lugar.x + self.lado() * SEPARACION_DE_LOS_PIES.x);
        let z = postura.lugar.z + hacia_el_frente * SEPARACION_DE_LOS_PIES.y;
        Vec3::new(x, nivel - HUNDIMIENTO_DEL_PIE, z)
    }

    pub fn marca(&self) -> Option<Vec3> {
        self.marca.map(|x| Vec3::new(x, self.pie.y, self.pie.z))
    }

    pub fn huesos(&self, postura: &Postura) -> Huesos {
        let cadera = postura.punto(ANCLAJES[self.puesto]);
        let tramo = self.pie - cadera;
        let largo = tramo.length().clamp(1.0, MUSLO + CANILLA - 0.1);
        let eje = tramo.normalize_or(Vec3::NEG_Y);
        let hasta_el_codo = (MUSLO * MUSLO - CANILLA * CANILLA + largo * largo) / (2.0 * largo);
        let altura = (MUSLO * MUSLO - hasta_el_codo * hasta_el_codo)
            .max(0.0)
            .sqrt();
        let afuera = Vec3::new(self.lado(), 0.35, 0.0);
        let salida = (afuera - eje * afuera.dot(eje)).normalize_or(Vec3::X);
        Huesos {
            cadera,
            rodilla: cadera + eje * hasta_el_codo + salida * altura,
            pie: self.pie,
        }
    }
}

impl Default for Patas {
    fn default() -> Self {
        Self {
            lista: std::array::from_fn(|puesto| Pata {
                vida: VIDA_DE_UNA_RODILLA,
                destello: 0.0,
                pie: Vec3::new(0.0, -60.0, -190.0),
                puesto,
                marca: None,
            }),
            reloj: 0.0,
            pasos: 0,
        }
    }
}

impl Patas {
    pub fn todas_rotas(&self) -> bool {
        self.lista.iter().all(Pata::esta_rota)
    }

    pub fn vida(&self) -> u32 {
        self.lista.iter().map(|pata| pata.vida).sum()
    }

    pub fn rotas(&self) -> usize {
        self.lista.iter().filter(|pata| pata.esta_rota()).count()
    }

    pub fn actualizar(&mut self, postura: &Postura, nivel: f32, delta: f32) -> Option<Vec3> {
        self.reloj += delta;
        let mut pisada = None;
        let turno = ORDEN[self.pasos % ORDEN.len()];
        let avance = self.reloj / DURACION_DEL_PASO;
        for (puesto, pata) in self.lista.iter_mut().enumerate() {
            apagar_destello(&mut pata.destello, delta);
            let reposo = pata.reposo(postura, nivel);
            let mut destino = reposo;
            let camina = puesto == turno && !pata.esta_rota();
            if camina {
                let vuelo = (avance / PARTE_EN_EL_AIRE).min(1.0);
                destino.y += ALTURA_DEL_PASO * (vuelo * PI).sin();
                destino.z -= VAIVEN_DEL_PASO * vuelo;
            }
            let ritmo = if camina { 12.0 } else { 7.0 };
            pata.pie = pata.pie.lerp(destino, factor_de_suavizado(ritmo, delta));
            pata.pie.z = destino.z;
            let antes = (self.reloj - delta) / DURACION_DEL_PASO;
            if camina && antes < PARTE_EN_EL_AIRE && avance >= PARTE_EN_EL_AIRE {
                pisada = Some(pata.pie);
            }
        }
        if avance >= 1.0 {
            self.reloj = 0.0;
            self.pasos += 1;
        }
        pisada
    }

    pub fn marcar(&mut self, columna: f32) {
        let delanteras = if columna < 0.0 { [0, 1] } else { [1, 0] };
        let elegida = delanteras
            .into_iter()
            .find(|puesto| !self.lista[*puesto].esta_rota());
        if let Some(puesto) = elegida {
            self.lista[puesto].marca = Some(columna);
        }
    }

    pub fn borrar_las_marcas(&mut self) {
        for pata in &mut self.lista {
            pata.marca = None;
        }
    }

    pub fn recibir_disparo(
        &mut self,
        postura: &Postura,
        punto: Vec3,
        radio: f32,
    ) -> Option<(Vec3, bool)> {
        let alcance = RADIO_DE_LA_RODILLA + radio;
        self.lista.iter_mut().find_map(|pata| {
            let rodilla = pata.huesos(postura).rodilla;
            if pata.esta_rota() || rodilla.distance(punto) > alcance {
                return None;
            }
            pata.vida -= 1;
            pata.destello = DURACION_DEL_DESTELLO;
            Some((rodilla, pata.esta_rota()))
        })
    }

    pub fn chocar_con(&self, postura: &Postura, nave: Vec3, radio: f32) -> Option<Vec3> {
        self.lista.iter().find_map(|pata| {
            let huesos = pata.huesos(postura);
            [
                (huesos.cadera, huesos.rodilla),
                (huesos.rodilla, huesos.pie),
            ]
            .into_iter()
            .map(|(desde, hasta)| nave - cercano(desde, hasta, nave))
            .find(|separacion| separacion.length() <= MEDIO_GROSOR + radio)
            .map(|separacion| separacion.with_z(0.0).normalize_or(Vec3::X))
        })
    }
}

pub fn cercano(desde: Vec3, hasta: Vec3, punto: Vec3) -> Vec3 {
    let tramo = hasta - desde;
    let avance = (punto - desde).dot(tramo) / tramo.length_squared().max(0.01);
    desde + tramo * avance.clamp(0.0, 1.0)
}
