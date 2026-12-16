use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::PasoDeDrenadora;
use crate::juego::piezas::{DURACION_DEL_DESTELLO, apagar_destello};
use crate::juego::sucesos::Suceso;
use crate::utilidades::{avance_entre, factor_de_suavizado};

pub const VIDA_DE_UNA_MANGUERA: u32 = 24;
pub const RADIO_DE_LA_BOCA: f32 = 5.0;
pub const TRAMOS: usize = 11;
const COLUMNAS: [f32; 3] = [-25.0, 0.0, 25.0];
const RAIZ: Vec3 = Vec3::new(0.85, -7.0, -124.0);
const REPOSO: Vec3 = Vec3::new(0.0, 15.0, -82.0);
const DESCANSO: f32 = 0.95;
const AVISO: f32 = 1.0;
const TIROS: u32 = 4;
const ENTRE_TIROS: f32 = 0.16;
const RAPIDEZ_DEL_TIRO: f32 = 104.0;
const AVISO_DEL_BARRIDO: f32 = 1.25;
const DURACION_DEL_BARRIDO: f32 = 1.35;
const ALCANCE_DEL_BARRIDO: f32 = 42.0;
const ALTURAS_DEL_BARRIDO: [f32; 2] = [8.0, 27.0];
const MEDIO_GROSOR: f32 = 4.6;
const ENTRE_APOYOS: f32 = 1.5;
const RAPIDEZ_DEL_APOYO: f32 = 92.0;
const CAIDA_DE_LA_ROTA: f32 = 2.2;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Gesto {
    Espera,
    Escupe { tiros: u32 },
    Barre { sentido: f32, altura: f32 },
}

pub struct Manguera {
    columna: f32,
    pub vida: u32,
    pub destello: f32,
    pub cabeza: Vec3,
    desde_la_rotura: f32,
}

pub struct Mangueras {
    pub lista: [Manguera; 3],
    turno: usize,
    ataques: usize,
    gesto: Gesto,
    reloj: f32,
    tiempo: f32,
    ya_golpeo: bool,
    hasta_el_apoyo: f32,
}

impl Manguera {
    pub fn esta_rota(&self) -> bool {
        self.vida == 0
    }

    pub fn se_hundio(&self) -> bool {
        self.esta_rota() && self.desde_la_rotura >= CAIDA_DE_LA_ROTA
    }

    pub fn raiz(&self, nivel: f32) -> Vec3 {
        Vec3::new(self.columna * RAIZ.x, nivel + RAIZ.y, RAIZ.z)
    }

    pub fn recorrido(&self, nivel: f32) -> [Vec3; TRAMOS + 1] {
        let raiz = self.raiz(nivel);
        let largo = raiz.distance(self.cabeza);
        let subida = raiz + Vec3::Y * (largo * 0.42 + 8.0);
        let cuello = self.cabeza + Vec3::new(0.0, largo * 0.12 + 5.0, -largo * 0.3);
        std::array::from_fn(|indice| {
            let avance = indice as f32 / TRAMOS as f32;
            let vuelta = 1.0 - avance;
            raiz * vuelta.powi(3)
                + subida * 3.0 * vuelta * vuelta * avance
                + cuello * 3.0 * vuelta * avance * avance
                + self.cabeza * avance.powi(3)
        })
    }
}

impl Default for Mangueras {
    fn default() -> Self {
        Self {
            lista: COLUMNAS.map(|columna| Manguera {
                columna,
                vida: VIDA_DE_UNA_MANGUERA,
                destello: 0.0,
                cabeza: Vec3::new(columna, -60.0, REPOSO.z),
                desde_la_rotura: 0.0,
            }),
            turno: 0,
            ataques: 0,
            gesto: Gesto::Espera,
            reloj: 0.0,
            tiempo: 0.0,
            ya_golpeo: false,
            hasta_el_apoyo: ENTRE_APOYOS,
        }
    }
}

impl Mangueras {
    pub fn todas_rotas(&self) -> bool {
        self.lista.iter().all(Manguera::esta_rota)
    }

    pub fn vida(&self) -> u32 {
        self.lista.iter().map(|manguera| manguera.vida).sum()
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeDrenadora) {
        self.tiempo += paso.delta;
        self.reloj += paso.delta;
        self.dirigir(paso);
        self.apoyar(paso);
        let suavizado = |ritmo| factor_de_suavizado(ritmo, paso.delta);
        for (indice, manguera) in self.lista.iter_mut().enumerate() {
            apagar_destello(&mut manguera.destello, paso.delta);
            if manguera.esta_rota() {
                manguera.desde_la_rotura += paso.delta;
                manguera.cabeza.y -= (6.0 + 26.0 * manguera.desde_la_rotura) * paso.delta;
                manguera.cabeza.x += (self.tiempo * 17.0).sin() * 22.0 * paso.delta;
                continue;
            }
            if paso.atrapa(manguera.cabeza) {
                continue;
            }
            let fase = self.tiempo * 1.1 + indice as f32 * 2.1;
            let mece = Vec3::new(fase.sin() * 5.0, (fase * 1.3).sin() * 3.0, 0.0);
            let reposo = Vec3::new(manguera.columna, paso.nivel, 0.0) + REPOSO + mece;
            let (destino, ritmo) = match self.gesto {
                Gesto::Barre { sentido, altura } if indice == self.turno => {
                    let giro = avance_entre(
                        self.reloj,
                        AVISO_DEL_BARRIDO,
                        AVISO_DEL_BARRIDO + DURACION_DEL_BARRIDO,
                    );
                    let x = -sentido * ALCANCE_DEL_BARRIDO * (giro * PI).cos();
                    (Vec3::new(x, paso.nivel + altura, -1.0), 7.0)
                }
                Gesto::Escupe { .. } if indice == self.turno => {
                    let hacia = paso.nave.extend(0.0) - reposo;
                    (reposo + hacia.normalize_or(Vec3::Z) * 9.0, 4.0)
                }
                _ => (reposo, 2.6),
            };
            manguera.cabeza = manguera.cabeza.lerp(destino, suavizado(ritmo));
        }
    }

    fn dirigir(&mut self, paso: &mut PasoDeDrenadora) {
        let rota = self.lista[self.turno].esta_rota();
        match self.gesto {
            Gesto::Espera if self.reloj >= DESCANSO && !paso.hay_tregua => self.elegir(paso.nave),
            Gesto::Escupe { .. } | Gesto::Barre { .. } if rota => self.descansar(),
            Gesto::Escupe { tiros } if self.reloj >= AVISO + tiros as f32 * ENTRE_TIROS => {
                if tiros >= TIROS {
                    self.descansar();
                    return;
                }
                let origen = self.lista[self.turno].cabeza;
                paso.tirar(origen, RAPIDEZ_DEL_TIRO);
                if tiros == 0 {
                    paso.sucesos.push(Suceso::ChorroAPresion);
                }
                self.gesto = Gesto::Escupe { tiros: tiros + 1 };
            }
            Gesto::Barre { .. } => {
                let antes = self.reloj - paso.delta;
                if antes < AVISO_DEL_BARRIDO && self.reloj >= AVISO_DEL_BARRIDO {
                    paso.sucesos.push(Suceso::MangueraBarre);
                }
                if self.reloj >= AVISO_DEL_BARRIDO + DURACION_DEL_BARRIDO + 0.2 {
                    self.descansar();
                }
            }
            _ => {}
        }
    }

    fn apoyar(&mut self, paso: &mut PasoDeDrenadora) {
        self.hasta_el_apoyo -= paso.delta;
        if self.hasta_el_apoyo > 0.0 || paso.hay_tregua {
            return;
        }
        self.hasta_el_apoyo = ENTRE_APOYOS;
        let turno = self.turno;
        let libres = self
            .lista
            .iter()
            .enumerate()
            .filter(|(indice, manguera)| *indice != turno && !manguera.esta_rota());
        for (_, manguera) in libres {
            paso.tirar(manguera.cabeza, RAPIDEZ_DEL_APOYO);
        }
    }

    fn elegir(&mut self, nave: Vec2) {
        let vivas = self.lista.len();
        self.turno = (1..=vivas)
            .map(|salto| (self.turno + salto) % vivas)
            .find(|indice| !self.lista[*indice].esta_rota())
            .unwrap_or(self.turno);
        self.reloj = 0.0;
        self.ya_golpeo = false;
        self.gesto = if self.ataques % 2 == 1 {
            let altura = ALTURAS_DEL_BARRIDO[(self.ataques / 2) % ALTURAS_DEL_BARRIDO.len()];
            let sentido = if nave.x > 0.0 { -1.0 } else { 1.0 };
            Gesto::Barre { sentido, altura }
        } else {
            Gesto::Escupe { tiros: 0 }
        };
        self.ataques += 1;
    }

    fn descansar(&mut self) {
        self.gesto = Gesto::Espera;
        self.reloj = 0.0;
    }

    pub fn aviso(&self) -> Option<(Vec3, f32)> {
        let duracion = match self.gesto {
            Gesto::Espera => return None,
            Gesto::Escupe { .. } => AVISO,
            Gesto::Barre { .. } => AVISO_DEL_BARRIDO,
        };
        let carga = (self.reloj / duracion).min(1.0);
        Some((self.lista[self.turno].cabeza, carga))
    }

    pub fn altura_del_barrido(&self) -> Option<f32> {
        match self.gesto {
            Gesto::Barre { altura, .. } if !self.lista[self.turno].esta_rota() => Some(altura),
            _ => None,
        }
    }

    pub fn chocar_con(&mut self, nave: Vec2, radio: f32) -> Option<Vec3> {
        self.altura_del_barrido()?;
        if self.ya_golpeo || self.reloj < AVISO_DEL_BARRIDO {
            return None;
        }
        let cabeza = self.lista[self.turno].cabeza;
        let separacion = nave - cabeza.truncate();
        let toca = cabeza.z.abs() <= 5.0 && separacion.length() <= MEDIO_GROSOR + radio;
        if !toca {
            return None;
        }
        self.ya_golpeo = true;
        Some(separacion.extend(0.0).normalize_or(Vec3::Y))
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<(Vec3, bool)> {
        let manguera = self.lista.iter_mut().find(|manguera| {
            !manguera.esta_rota() && manguera.cabeza.distance(punto) <= RADIO_DE_LA_BOCA + radio
        })?;
        manguera.vida -= 1;
        manguera.destello = DURACION_DEL_DESTELLO;
        Some((manguera.cabeza, manguera.esta_rota()))
    }

    pub fn latido(&self) -> f32 {
        0.75 + 0.25 * (self.tiempo * TAU * 0.8).sin()
    }
}
