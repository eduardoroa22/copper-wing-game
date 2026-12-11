use glam::Vec3;

use super::amenazas::{Baja, Blanco};
use super::escenario::{RADIO_DEL_FUMIGADOR, boquillas_del_fumigador, forma_del_fumigador};
use super::piezas::{Pieza, Piezas};
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const PRIMERA_ESPERA: f32 = 1.5;
const INTERVALO: f32 = 8.0;
const LATERAL_DE_ENTRADA: f32 = 62.0;
const ALTURA_MINIMA: f32 = -12.0;
const ALTURA_MAXIMA: f32 = 14.0;
const PROFUNDIDAD_MINIMA: f32 = -260.0;
const PROFUNDIDAD_MAXIMA: f32 = -170.0;
const VELOCIDAD_LATERAL: f32 = 20.0;
const FRACCION_DEL_AVANCE: f32 = 0.3;
const LIMITE_TRASERO: f32 = 25.0;
const VIDA: u32 = 4;
const RITMO_DE_NUBES: f32 = 0.4;
const TAMANIO_INICIAL_DE_NUBE: f32 = 2.0;
const TAMANIO_FINAL_DE_NUBE: f32 = 8.5;
const CRECIMIENTO_DE_NUBE: f32 = 1.6;
const CAIDA_DE_NUBE: f32 = 1.5;
const BOCANADAS: [(Vec3, f32); 4] = [
    (Vec3::new(0.0, 0.0, 0.0), 1.0),
    (Vec3::new(0.55, 0.3, 0.2), 0.75),
    (Vec3::new(-0.5, -0.15, -0.3), 0.8),
    (Vec3::new(0.1, 0.45, -0.2), 0.6),
];
const COLOR_DEL_HUMO: [f32; 3] = [0.62, 0.68, 0.48];
const COBERTURA_DEL_HUMO: f32 = 0.8;
const VIDA_DEL_HUMO: f32 = 3.5;
const SEMILLA: u32 = 5150;

struct Fumigador {
    posicion: Vec3,
    sentido: f32,
    vida: u32,
    espera_de_nube: f32,
}

struct Nube {
    posicion: Vec3,
    edad: f32,
}

pub struct Fumigadores {
    fumigadores: Vec<Fumigador>,
    nubes: Vec<Nube>,
    azar: Azar,
    espera: f32,
}

impl Fumigadores {
    pub fn nuevos() -> Self {
        Self {
            fumigadores: Vec::new(),
            nubes: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            espera: PRIMERA_ESPERA,
        }
    }

    pub fn actualizar(
        &mut self,
        delta: f32,
        velocidad_de_avance: f32,
        activos: bool,
        trampa: Option<Trampa>,
    ) {
        self.espera -= delta;
        if activos && self.espera <= 0.0 {
            self.espera = INTERVALO;
            self.lanzar();
        }
        for fumigador in &mut self.fumigadores {
            if atrapa(trampa, fumigador.posicion) {
                continue;
            }
            fumigador.posicion.x += fumigador.sentido * VELOCIDAD_LATERAL * delta;
            fumigador.posicion.z += velocidad_de_avance * FRACCION_DEL_AVANCE * delta;
            fumigador.espera_de_nube -= delta;
            if fumigador.espera_de_nube <= 0.0 {
                fumigador.espera_de_nube = RITMO_DE_NUBES;
                self.nubes.push(Nube {
                    posicion: boquillas_del_fumigador(fumigador.posicion, fumigador.sentido),
                    edad: 0.0,
                });
            }
        }
        for nube in &mut self.nubes {
            nube.posicion.z += velocidad_de_avance * delta;
            nube.posicion.y -= CAIDA_DE_NUBE * delta;
            nube.edad += delta;
        }
        self.fumigadores.retain(|fumigador| {
            fumigador.posicion.x.abs() <= LATERAL_DE_ENTRADA + 5.0
                && fumigador.posicion.z <= LIMITE_TRASERO
        });
        self.nubes.retain(|nube| nube.posicion.z <= LIMITE_TRASERO);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.indice_del_que_toca(punto, radio)?;
        let fumigador = &mut self.fumigadores[indice];
        fumigador.vida -= 1;
        if fumigador.vida > 0 {
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnSilo,
            });
        }
        let caido = self.fumigadores.swap_remove(indice);
        Some(Baja {
            lugar: caido.posicion,
            suceso: Suceso::FumigadorDerribado,
        })
    }

    pub fn choca_con(&self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self.indice_del_que_toca(lugar, radio)?;
        Some(self.fumigadores[indice].posicion)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for fumigador in &self.fumigadores {
            let forma = forma_del_fumigador(fumigador.posicion, fumigador.sentido);
            piezas.push((Pieza::Fumigador, forma));
        }
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.nubes.iter().flat_map(|nube| {
            let crecimiento = (nube.edad / CRECIMIENTO_DE_NUBE).min(1.0);
            let radio = TAMANIO_INICIAL_DE_NUBE
                + (TAMANIO_FINAL_DE_NUBE - TAMANIO_INICIAL_DE_NUBE) * crecimiento;
            let desvanecido = (1.0 - nube.edad / VIDA_DEL_HUMO).clamp(0.0, 1.0);
            BOCANADAS.iter().map(move |(desvio, tamanio)| {
                let [rojo, verde, azul] = COLOR_DEL_HUMO;
                let cobertura = COBERTURA_DEL_HUMO * desvanecido;
                Resplandor::redondo(
                    nube.posicion + *desvio * radio,
                    radio * tamanio,
                    [
                        rojo * cobertura,
                        verde * cobertura,
                        azul * cobertura,
                        cobertura,
                    ],
                )
            })
        })
    }

    pub fn blancos(&self, avance: f32) -> impl Iterator<Item = Blanco> + '_ {
        self.fumigadores.iter().map(move |fumigador| Blanco {
            centro: fumigador.posicion,
            velocidad: Vec3::new(
                fumigador.sentido * VELOCIDAD_LATERAL,
                0.0,
                avance * FRACCION_DEL_AVANCE,
            ),
            radio: RADIO_DEL_FUMIGADOR,
        })
    }

    #[cfg(test)]
    pub fn posiciones(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fumigadores.iter().map(|fumigador| fumigador.posicion)
    }

    fn indice_del_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        let alcance = RADIO_DEL_FUMIGADOR + radio;
        self.fumigadores
            .iter()
            .position(|fumigador| fumigador.posicion.distance_squared(punto) <= alcance * alcance)
    }

    fn lanzar(&mut self) {
        let sentido = if self.azar.fraccion() < 0.5 {
            1.0
        } else {
            -1.0
        };
        let posicion = Vec3::new(
            -sentido * LATERAL_DE_ENTRADA,
            self.azar.entre(ALTURA_MINIMA, ALTURA_MAXIMA),
            self.azar.entre(PROFUNDIDAD_MINIMA, PROFUNDIDAD_MAXIMA),
        );
        self.fumigadores.push(Fumigador {
            posicion,
            sentido,
            vida: VIDA,
            espera_de_nube: 0.0,
        });
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Fumigadores, VIDA};
    use crate::juego::sucesos::Suceso;

    #[test]
    fn el_fumigador_cruza_soltando_nubes_y_cae_a_disparos() {
        let mut fumigadores = Fumigadores::nuevos();
        for _ in 0..(1.6 * 60.0) as u32 {
            fumigadores.actualizar(1.0 / 60.0, 70.0, true, None);
        }
        let lugar = fumigadores.posiciones().next().unwrap_or_default();
        for _ in 0..60 {
            fumigadores.actualizar(1.0 / 60.0, 70.0, true, None);
        }
        let ahora = fumigadores.posiciones().next().unwrap_or_default();
        assert!((ahora.x - lugar.x).abs() > 15.0);
        assert!(fumigadores.humo().count() > 0);
        let mut ultimo = None;
        for _ in 0..VIDA {
            ultimo = fumigadores
                .recibir_disparo(ahora, 0.5)
                .map(|baja| baja.suceso);
        }
        assert_eq!(ultimo, Some(Suceso::FumigadorDerribado));
        assert_eq!(fumigadores.posiciones().count(), 0);
    }

    #[test]
    fn apagados_no_llegan_nuevos() {
        let mut fumigadores = Fumigadores::nuevos();
        for _ in 0..600 {
            fumigadores.actualizar(1.0 / 60.0, 70.0, false, None);
        }
        assert_eq!(fumigadores.posiciones().count(), 0);
    }
}
