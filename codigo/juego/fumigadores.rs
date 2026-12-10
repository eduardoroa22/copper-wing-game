use glam::{Quat, Vec3};

use super::amenazas::Baja;
use super::piezas::{Pieza, Piezas, caja, caja_girada};
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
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
const RADIO: f32 = 3.4;
const RITMO_DE_NUBES: f32 = 0.4;
const TAMANIO_INICIAL_DE_NUBE: f32 = 2.5;
const TAMANIO_FINAL_DE_NUBE: f32 = 7.5;
const CRECIMIENTO_DE_NUBE: f32 = 1.6;
const CAIDA_DE_NUBE: f32 = 1.5;
const GIRO_DE_NUBE: f32 = 0.4;
const BOCANADAS: [Vec3; 3] = [
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(0.45, 0.25, 0.2),
    Vec3::new(-0.4, -0.2, -0.3),
];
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
                    posicion: fumigador.posicion - Vec3::Y,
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
            let centro = fumigador.posicion;
            let cola = centro + Vec3::new(-fumigador.sentido * 3.3, 1.0, 0.0);
            piezas.push((Pieza::Acero, caja(centro, Vec3::new(7.0, 1.6, 2.2))));
            piezas.push((
                Pieza::Naranja,
                caja(centro + Vec3::Y * 0.2, Vec3::new(1.6, 0.3, 9.0)),
            ));
            piezas.push((Pieza::Naranja, caja(cola, Vec3::new(0.4, 1.6, 1.2))));
            piezas.push((
                Pieza::Toxico,
                caja(centro + Vec3::Y * 1.3, Vec3::new(2.4, 1.3, 1.6)),
            ));
            piezas.push((
                Pieza::Acero,
                caja(centro - Vec3::Y * 1.2, Vec3::new(0.6, 0.8, 0.6)),
            ));
        }
        for nube in &self.nubes {
            let crecimiento = (nube.edad / CRECIMIENTO_DE_NUBE).min(1.0);
            let lado = TAMANIO_INICIAL_DE_NUBE
                + (TAMANIO_FINAL_DE_NUBE - TAMANIO_INICIAL_DE_NUBE) * crecimiento;
            let giro = Quat::from_rotation_y(nube.edad * GIRO_DE_NUBE)
                * Quat::from_rotation_x(nube.edad * GIRO_DE_NUBE * 0.7);
            for bocanada in BOCANADAS {
                let centro = nube.posicion + bocanada * lado;
                piezas.push((
                    Pieza::Nube,
                    caja_girada(centro, Vec3::splat(lado * 0.8), giro),
                ));
            }
        }
    }

    #[cfg(test)]
    pub fn posiciones(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fumigadores.iter().map(|fumigador| fumigador.posicion)
    }

    fn indice_del_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        let alcance = RADIO + radio;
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
    use crate::juego::piezas::{Pieza, Piezas};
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
        let mut piezas = Piezas::new();
        fumigadores.agregar_piezas(&mut piezas);
        assert!(piezas.iter().any(|(pieza, _)| *pieza == Pieza::Nube));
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
