use glam::{Vec2, Vec3};

use super::compuerta::Compuerta;
use super::contacto::Contacto;
use super::contrato::{ChoqueInterior, PasoDeIncursion};
use super::engranaje::{Engranaje, RADIO_DEL_EJE};
use super::escoltas::Escuadrilla;
use super::guion_del_conducto::{
    ENTRADA_DE_LAS_PIEZAS, GUION_DEL_CONDUCTO, LIMITE_DE_LAS_PIEZAS, Pieza,
};
use super::rodillo::Rodillo;
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::sucesos::Suceso;

const SEMILLA_DE_LAS_ESCOLTAS: u32 = 4242;
const PROFUNDIDAD_DE_LAS_ESCOLTAS: f32 = -75.0;
const SEPARACION_DE_LAS_ESCOLTAS: [Vec2; 3] = [
    Vec2::new(-7.0, -1.0),
    Vec2::new(0.0, 2.5),
    Vec2::new(7.0, -1.0),
];
const VISTA_DEL_EJE: f32 = -235.0;

pub struct ObstaculosInteriores {
    pub(super) compuertas: Vec<Compuerta>,
    pub(super) rodillos: Vec<Rodillo>,
    pub(super) engranajes: Vec<Engranaje>,
    pub(super) escoltas: Escuadrilla,
    siguiente: usize,
    roces: u32,
    traba_para_capturas: bool,
}

impl Default for ObstaculosInteriores {
    fn default() -> Self {
        Self {
            compuertas: Vec::with_capacity(4),
            rodillos: Vec::with_capacity(2),
            engranajes: Vec::with_capacity(2),
            escoltas: Escuadrilla::nueva(SEMILLA_DE_LAS_ESCOLTAS, PROFUNDIDAD_DE_LAS_ESCOLTAS),
            siguiente: 0,
            roces: 0,
            traba_para_capturas: super::depuracion_de_sabotaje::trabar_engranajes(),
        }
    }
}

impl ObstaculosInteriores {
    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion, tiempo_en_el_conducto: f32) {
        while let Some((momento, pieza)) = GUION_DEL_CONDUCTO.get(self.siguiente) {
            if *momento > tiempo_en_el_conducto {
                break;
            }
            self.colocar(*pieza, paso);
            self.siguiente += 1;
        }
        let delta = paso.delta;
        let recorrido = paso.velocidad_de_avance * delta;
        self.compuertas
            .iter_mut()
            .for_each(|compuerta| compuerta.avanzar(recorrido));
        self.rodillos
            .iter_mut()
            .for_each(|rodillo| rodillo.avanzar(recorrido, delta));
        for engranaje in &mut self.engranajes {
            engranaje.avanzar(recorrido, delta);
            let forzada = self.traba_para_capturas && engranaje.z > -150.0;
            let trampa = paso.trampa.or_else(|| {
                forzada.then_some(crate::juego::trampa::Trampa {
                    centro: engranaje.centro(),
                    radio: 2.0,
                })
            });
            if engranaje.trabar_si(trampa) {
                paso.sucesos.push(Suceso::EngranajeAtascado);
            }
        }
        self.escoltas.actualizar(paso);
        for _ in 0..std::mem::take(&mut self.roces) {
            paso.sucesos.push(Suceso::RoceHeroico);
        }
        self.compuertas
            .retain(|pieza| pieza.z <= LIMITE_DE_LAS_PIEZAS);
        self.rodillos
            .retain(|pieza| pieza.z <= LIMITE_DE_LAS_PIEZAS);
        self.engranajes
            .retain(|pieza| pieza.z <= LIMITE_DE_LAS_PIEZAS);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if let Some(lugar) = self.escoltas.derribar_en(punto, radio) {
            return Some(Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
            });
        }
        for engranaje in &mut self.engranajes {
            if let Some(frena) = engranaje.recibir_en_el_eje(punto, radio) {
                let suceso = if frena {
                    Suceso::ImpactoEnJefe
                } else {
                    Suceso::ImpactoEnEnemigo
                };
                return Some(Baja {
                    lugar: punto,
                    suceso,
                });
            }
        }
        let absorbe = self.compuertas.iter().any(|pieza| pieza.absorbe(punto))
            || self.rodillos.iter().any(|pieza| pieza.absorbe(punto))
            || self.engranajes.iter().any(|pieza| pieza.absorbe(punto));
        absorbe.then_some(Baja {
            lugar: punto,
            suceso: Suceso::CascoBlindado,
        })
    }

    pub fn evaluar_choque(&mut self, lugar: Vec3, radio: f32) -> Option<ChoqueInterior> {
        let contacto = self
            .compuertas
            .iter_mut()
            .find_map(|pieza| pieza.contacto(lugar, radio))
            .or_else(|| {
                self.rodillos
                    .iter_mut()
                    .find_map(|pieza| pieza.contacto(lugar, radio))
            })
            .or_else(|| {
                self.engranajes
                    .iter_mut()
                    .find_map(|pieza| pieza.contacto(lugar, radio))
            })?;
        Some(match contacto {
            Contacto::Golpe(alejamiento) => ChoqueInterior {
                alejamiento,
                es_roce: false,
            },
            Contacto::Roce => {
                self.roces += 1;
                ChoqueInterior {
                    alejamiento: Vec2::ZERO,
                    es_roce: true,
                }
            }
        })
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.engranajes
            .iter()
            .filter(|engranaje| {
                engranaje.z > VISTA_DEL_EJE
                    && engranaje.z < -10.0
                    && !engranaje.esta_atascado()
                    && !engranaje.esta_frenado()
            })
            .map(|engranaje| Blanco {
                centro: engranaje.centro(),
                velocidad: Vec3::ZERO,
                radio: RADIO_DEL_EJE,
            })
            .chain(self.escoltas.blancos())
    }

    fn colocar(&mut self, pieza: Pieza, paso: &mut PasoDeIncursion) {
        let z = ENTRADA_DE_LAS_PIEZAS;
        match pieza {
            Pieza::Compuerta {
                ranura,
                hueco,
                ancho,
            } => self
                .compuertas
                .push(Compuerta::nueva(z, ranura, hueco, ancho)),
            Pieza::Rodillo {
                barrido,
                centro,
                amplitud,
                periodo,
            } => self
                .rodillos
                .push(Rodillo::nuevo(z, barrido, centro, amplitud, periodo)),
            Pieza::Engranaje { angulo, velocidad } => {
                self.engranajes.push(Engranaje::nuevo(z, angulo, velocidad))
            }
            Pieza::Bidon(lugar) => paso.recolectables.soltar_bidon(lugar.extend(z)),
            Pieza::Escoltas(centro) => {
                for puesto in SEPARACION_DE_LAS_ESCOLTAS {
                    let lugar = centro + puesto;
                    self.escoltas.lanzar(lugar.extend(z), lugar);
                }
            }
        }
    }
}
