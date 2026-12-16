mod consultas;
mod deposito;
mod mangueras;
mod medidas;
mod olas;
mod paseo;
mod patas;
#[cfg(test)]
mod pruebas;
mod vista;

pub use self::vista::componer_la_drenadora;

use std::f32::consts::PI;

use glam::{Quat, Vec2, Vec3};

use self::deposito::Deposito;
use self::mangueras::Mangueras;
use self::medidas::Postura;
use self::olas::Olas;
use self::paseo::{LEJANIA_DE_LA_MARCHA, Paseo, Tramo};
use self::patas::Patas;
use super::piezas::apagar_destello;
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::utilidades::{avance_entre, factor_de_suavizado};

const AGUA_LLENA: f32 = 0.0;
const AGUA_A_MEDIAS: f32 = 8.0;
const AGUA_SECA: f32 = 27.0;
const LLEGADA: f32 = 5.0;
const LEVANTARSE: f32 = 4.0;
const CAIDA: f32 = 3.4;
const REVENTON: f32 = 2.4;
const ENTRE_GRIETAS: f32 = 0.45;
const HUNDIMIENTO: f32 = 1.5;
const OLA: f32 = 6.5;
const LEJANIA_SUMERGIDA: f32 = -205.0;
const ALTURA_SUMERGIDA: f32 = -29.0;
const ALTURA_DE_PIE: f32 = 33.0;
const ALTURA_CAIDA: f32 = -11.0;
const ALTURA_HUNDIDA: f32 = -70.0;
const LEJANIA_CAIDA: f32 = -116.0;
const PISADAS_POR_OLA: u32 = 2;
const TECHO_DE_LA_OLA_FINAL: f32 = 4.0;
const ESPERA_DE_LOS_SENSORES: f32 = 1.45;
const RAPIDEZ_DE_LOS_SENSORES: f32 = 102.0;
const ANGULO_DE_LOS_SENSORES: f32 = 0.1;
const ESCORA_POR_PATA: f32 = 0.05;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Fase {
    Llegada,
    Mangueras,
    SeLevanta,
    Patas,
    Caida,
    Deposito,
    Reventon,
    Ola,
    Vencida,
}

pub struct PasoDeDrenadora<'a> {
    pub delta: f32,
    pub nave: Vec2,
    pub nivel: f32,
    pub trampa: Option<Trampa>,
    pub hay_tregua: bool,
    pub disparos: &'a mut Proyectiles,
    pub sucesos: &'a mut Vec<Suceso>,
}

pub struct Drenadora {
    fase: Fase,
    reloj: f32,
    tiempo: f32,
    postura: Postura,
    mangueras: Mangueras,
    patas: Patas,
    paseo: Paseo,
    deposito: Deposito,
    olas: Olas,
    pisadas: u32,
    espera_de_los_sensores: f32,
}

impl PasoDeDrenadora<'_> {
    pub fn atrapa(&self, punto: Vec3) -> bool {
        atrapa(self.trampa, punto)
    }

    pub fn tirar(&mut self, origen: Vec3, rapidez: f32) {
        self.tirar_en_abanico(origen, rapidez, 0, 0.0);
    }

    pub fn tirar_en_abanico(&mut self, origen: Vec3, rapidez: f32, pares: i32, angulo: f32) {
        let hacia = (self.nave.extend(0.0) - origen).normalize_or(Vec3::Z);
        for puesto in -pares..=pares {
            let giro = Quat::from_rotation_y(angulo * puesto as f32);
            self.disparos.lanzar(origen, giro * hacia * rapidez);
        }
    }
}

impl Drenadora {
    pub fn desde(fase: Fase) -> Self {
        Self {
            fase,
            reloj: 0.0,
            tiempo: 0.0,
            postura: Postura {
                lugar: Vec3::new(0.0, -70.0, LEJANIA_SUMERGIDA),
                alabeo: 0.0,
                cabeceo: 0.0,
            },
            mangueras: Mangueras::default(),
            patas: Patas::default(),
            paseo: Paseo::default(),
            deposito: Deposito::default(),
            olas: Olas::default(),
            pisadas: 0,
            espera_de_los_sensores: ESPERA_DE_LOS_SENSORES,
        }
    }

    pub fn actualizar(&mut self, mut paso: PasoDeDrenadora) {
        self.reloj += paso.delta;
        self.tiempo += paso.delta;
        self.olas.actualizar(paso.delta);
        match self.fase {
            Fase::Llegada => {
                if self.reloj <= paso.delta {
                    paso.sucesos.push(Suceso::DrenadoraLlega);
                }
                self.pasar_si(LLEGADA, Fase::Mangueras);
            }
            Fase::Mangueras => {
                self.mangueras.actualizar(&mut paso);
                if self.mangueras.todas_rotas() {
                    self.pasar_a(Fase::SeLevanta);
                    paso.sucesos.push(Suceso::DrenadoraSeLevanta);
                }
            }
            Fase::SeLevanta => {
                self.mangueras.actualizar(&mut paso);
                self.patas.actualizar(&self.postura, paso.nivel, paso.delta);
                self.pasar_si(LEVANTARSE, Fase::Patas);
            }
            Fase::Patas => self.pasear(&mut paso),
            Fase::Caida => {
                if self.pasar_si(CAIDA, Fase::Deposito) {
                    paso.sucesos.push(Suceso::DrenadoraCae);
                }
            }
            Fase::Deposito => {
                self.deposito.actualizar(&self.postura, &mut paso);
                if self.deposito.revento() {
                    self.pasar_a(Fase::Reventon);
                    paso.sucesos.push(Suceso::DepositoRevienta);
                }
            }
            Fase::Reventon => {
                self.resquebrajar(&mut paso);
                if self.pasar_si(REVENTON, Fase::Ola) {
                    self.olas
                        .levantar_la_grande(LEJANIA_CAIDA, TECHO_DE_LA_OLA_FINAL);
                    paso.sucesos.push(Suceso::OlaGigante);
                }
            }
            Fase::Ola => {
                if self.pasar_si(OLA, Fase::Vencida) {
                    paso.sucesos.push(Suceso::DrenadoraVencida);
                }
            }
            Fase::Vencida => {}
        }
        self.acomodar(&paso);
    }

    fn resquebrajar(&mut self, paso: &mut PasoDeDrenadora) {
        apagar_destello(&mut self.deposito.destello, paso.delta);
        let toca = |reloj: f32| (reloj / ENTRE_GRIETAS).floor();
        if toca(self.reloj) > toca(self.reloj - paso.delta) {
            paso.sucesos.push(Suceso::GrietaEnElDeposito);
        }
    }

    fn pasar_si(&mut self, duracion: f32, fase: Fase) -> bool {
        let toca = self.reloj >= duracion;
        if toca {
            self.pasar_a(fase);
        }
        toca
    }

    fn pasar_a(&mut self, fase: Fase) {
        self.fase = fase;
        self.reloj = 0.0;
        if fase == Fase::Caida {
            self.olas.vaciar();
        }
    }

    fn pasear(&mut self, paso: &mut PasoDeDrenadora) {
        if let Some(Tramo::Detras) = self.paseo.actualizar(paso.delta) {
            self.patas.borrar_las_marcas();
        }
        if self.paseo.toca_marcar(paso.delta) {
            self.patas.marcar(paso.nave.x);
        }
        if let Some(pie) = self.patas.actualizar(&self.postura, paso.nivel, paso.delta) {
            paso.sucesos.push(Suceso::PisadaColosal);
            self.pisadas += 1;
            let hace_ola =
                self.paseo.tramo == Tramo::Marcha && self.pisadas.is_multiple_of(PISADAS_POR_OLA);
            if hace_ola && !paso.hay_tregua {
                self.olas.levantar_una_pisada(pie.z);
            }
        }
        self.mirar_con_los_sensores(paso);
        if self.patas.todas_rotas() {
            self.pasar_a(Fase::Caida);
            paso.sucesos.push(Suceso::DrenadoraSeDesploma);
        }
    }

    fn mirar_con_los_sensores(&mut self, paso: &mut PasoDeDrenadora) {
        self.espera_de_los_sensores -= paso.delta;
        let mira = self.paseo.tramo == Tramo::Marcha && !paso.hay_tregua;
        if !mira || self.espera_de_los_sensores > 0.0 {
            return;
        }
        self.espera_de_los_sensores = ESPERA_DE_LOS_SENSORES;
        for sensor in medidas::SENSORES {
            let origen = self.postura.punto(sensor);
            paso.tirar_en_abanico(origen, RAPIDEZ_DE_LOS_SENSORES, 1, ANGULO_DE_LOS_SENSORES);
        }
    }

    fn acomodar(&mut self, paso: &PasoDeDrenadora) {
        let vaiven = (self.tiempo * 0.5).sin();
        let (destino, ritmo) = match self.fase {
            Fase::Llegada | Fase::Mangueras => (
                Vec3::new(vaiven * 6.0, ALTURA_SUMERGIDA, LEJANIA_SUMERGIDA),
                0.9,
            ),
            Fase::SeLevanta => (Vec3::new(0.0, ALTURA_DE_PIE, LEJANIA_DE_LA_MARCHA), 1.1),
            Fase::Patas => {
                let hundida = self.patas.rotas() as f32 * 1.2;
                let paseo = Vec3::new(vaiven * 4.0, ALTURA_DE_PIE - hundida, self.paseo.lejania());
                (paseo, 5.0)
            }
            Fase::Caida => (Vec3::new(0.0, ALTURA_CAIDA, LEJANIA_CAIDA), 1.9),
            Fase::Ola | Fase::Vencida => (Vec3::new(0.0, ALTURA_HUNDIDA, LEJANIA_CAIDA), 1.6),
            _ => (Vec3::new(0.0, ALTURA_CAIDA, LEJANIA_CAIDA), 4.0),
        };
        let suavizado = factor_de_suavizado(ritmo, paso.delta);
        self.postura.lugar = self.postura.lugar.lerp(destino, suavizado);
        if self.fase == Fase::Patas {
            self.postura.lugar.z = destino.z;
        }
        let escora = match self.fase {
            Fase::Patas => self.patas.rotas() as f32 * ESCORA_POR_PATA,
            Fase::Caida => 0.2 * (avance_entre(self.reloj, 0.0, CAIDA) * PI).sin(),
            Fase::Reventon => (self.tiempo * 46.0).sin() * 0.025,
            Fase::Ola => 0.35,
            _ => vaiven * 0.02,
        };
        self.postura.alabeo += (escora - self.postura.alabeo) * suavizado;
    }
}
