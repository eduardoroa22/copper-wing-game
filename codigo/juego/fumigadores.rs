use glam::Vec3;

use super::amenazas::{Baja, Blanco};
use super::escenario::{
    RADIO_DEL_FUMIGADOR, boquillas_del_fumigador, faro_del_fumigador, forma_del_fumigador,
};
use super::nubes_toxicas::NubesToxicas;
use super::piezas::{DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello};
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const PRIMERA_ESPERA: f32 = 1.5;
pub const INTERVALO_ENTRE_FUMIGADORES: f32 = 11.0;
const MAXIMO_A_LA_VEZ: usize = 2;
pub const LATERAL_DE_ENTRADA: f32 = 170.0;
pub const BORDE_DE_LA_PANTALLA: f32 = 122.0;
const ALTURA_MINIMA: f32 = -16.0;
const ALTURA_MAXIMA: f32 = 16.0;
pub const PROFUNDIDAD_DEL_FUMIGADOR: f32 = -110.0;
const VELOCIDAD_EN_LA_FRANJA: f32 = 14.0;
const VELOCIDAD_EXTRA_FUERA: f32 = 26.0;
const INICIO_DE_LA_PRISA: f32 = 45.0;
const FIN_DE_LA_PRISA: f32 = 130.0;
const LIMITE_TRASERO: f32 = 25.0;
pub const VIDA_DEL_FUMIGADOR: u32 = 6;
const RITMO_DE_NUBES: f32 = 0.16;
const RADIO_DEL_FARO: f32 = 2.8;
const COLOR_DEL_FARO: [f32; 4] = [1.4, 0.10, 0.05, 0.6];
const NUCLEO_DEL_FARO: [f32; 3] = [1.0, 0.8, 0.7];
const TAMANIO_DEL_NUCLEO_DEL_FARO: f32 = 0.3;
const CICLO_DEL_FARO: f32 = 0.6;
const ENCENDIDO_DEL_FARO: f32 = 0.25;
const ADELANTO_DEL_FARO: Vec3 = Vec3::new(0.0, 0.0, 3.5);
const SEMILLA: u32 = 5150;

struct Fumigador {
    posicion: Vec3,
    sentido: f32,
    vida: u32,
    espera_de_nube: f32,
    reloj: f32,
    destello: f32,
    escapa_avisado: bool,
    origen: u32,
}

impl Fumigador {
    fn avance_del_cruce(&self) -> f32 {
        self.posicion.x * self.sentido
    }

    fn se_acerca(&self) -> bool {
        self.avance_del_cruce() < -BORDE_DE_LA_PANTALLA
    }

    fn esta_cruzando(&self) -> bool {
        self.posicion.x.abs() <= BORDE_DE_LA_PANTALLA
    }

    fn velocidad_lateral(&self) -> f32 {
        let prisa = suavizado(INICIO_DE_LA_PRISA, FIN_DE_LA_PRISA, self.posicion.x.abs());
        self.sentido * (VELOCIDAD_EN_LA_FRANJA + VELOCIDAD_EXTRA_FUERA * prisa)
    }
}

fn suavizado(desde: f32, hasta: f32, valor: f32) -> f32 {
    let avance = ((valor - desde) / (hasta - desde)).clamp(0.0, 1.0);
    avance * avance * (3.0 - 2.0 * avance)
}

pub struct Fumigadores {
    fumigadores: Vec<Fumigador>,
    nubes: NubesToxicas,
    azar: Azar,
    espera: f32,
    lanzados: u32,
}

impl Fumigadores {
    pub fn nuevos() -> Self {
        Self {
            fumigadores: Vec::new(),
            nubes: NubesToxicas::default(),
            azar: Azar::nuevo(SEMILLA),
            espera: PRIMERA_ESPERA,
            lanzados: 0,
        }
    }

    pub fn actualizar(
        &mut self,
        delta: f32,
        velocidad_de_avance: f32,
        activos: bool,
        trampa: Option<Trampa>,
        sucesos: &mut Vec<Suceso>,
    ) {
        self.espera -= delta;
        if activos && self.espera <= 0.0 && self.fumigadores.len() < MAXIMO_A_LA_VEZ {
            self.espera = INTERVALO_ENTRE_FUMIGADORES;
            self.lanzar();
            sucesos.push(Suceso::FumigadorAvisa);
        }
        for fumigador in &mut self.fumigadores {
            fumigador.reloj += delta;
            apagar_destello(&mut fumigador.destello, delta);
            if atrapa(trampa, fumigador.posicion) {
                continue;
            }
            fumigador.posicion.x += fumigador.velocidad_lateral() * delta;
            if fumigador.avance_del_cruce() > BORDE_DE_LA_PANTALLA && !fumigador.escapa_avisado {
                fumigador.escapa_avisado = true;
                sucesos.push(Suceso::FumigadorEscapa);
            }
            fumigador.espera_de_nube -= delta;
            if fumigador.esta_cruzando() && fumigador.espera_de_nube <= 0.0 {
                fumigador.espera_de_nube = RITMO_DE_NUBES;
                let boquillas = boquillas_del_fumigador(fumigador.posicion, fumigador.sentido);
                self.nubes.soltar(boquillas, fumigador.origen);
            }
        }
        self.nubes
            .actualizar(velocidad_de_avance, delta, LIMITE_TRASERO);
        self.fumigadores
            .retain(|fumigador| fumigador.avance_del_cruce() <= LATERAL_DE_ENTRADA);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.indice_del_que_toca(punto, radio)?;
        let fumigador = &mut self.fumigadores[indice];
        fumigador.vida -= 1;
        if fumigador.vida > 0 {
            fumigador.destello = DURACION_DEL_DESTELLO;
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        let caido = self.fumigadores.swap_remove(indice);
        let a_tiempo = caido.avance_del_cruce() < 0.0;
        if a_tiempo {
            self.nubes.disipar_de(caido.origen);
        }
        Some(Baja {
            lugar: caido.posicion,
            suceso: if a_tiempo {
                Suceso::FumigadorDerribadoATiempo
            } else {
                Suceso::FumigadorDerribado
            },
        })
    }

    pub fn choca_con(&self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self.indice_del_que_toca(lugar, radio)?;
        Some(self.fumigadores[indice].posicion)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for fumigador in &self.fumigadores {
            let forma = forma_del_fumigador(fumigador.posicion, fumigador.sentido);
            let fuerza = fuerza_del_destello(fumigador.destello);
            piezas.push((Pieza::Fumigador, forma, fuerza));
        }
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.nubes.humo()
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.fumigadores
            .iter()
            .filter(|fumigador| fumigador.reloj % CICLO_DEL_FARO < ENCENDIDO_DEL_FARO)
            .map(|fumigador| {
                let lugar =
                    faro_del_fumigador(fumigador.posicion, fumigador.sentido) + ADELANTO_DEL_FARO;
                Resplandor::redondo(lugar, RADIO_DEL_FARO, COLOR_DEL_FARO)
                    .con_nucleo(NUCLEO_DEL_FARO, TAMANIO_DEL_NUCLEO_DEL_FARO)
            })
    }

    pub fn aviso(&self) -> Option<(f32, f32)> {
        self.fumigadores
            .iter()
            .find(|fumigador| fumigador.se_acerca())
            .map(|fumigador| (fumigador.sentido, fumigador.posicion.y))
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.fumigadores.iter().map(|fumigador| Blanco {
            centro: fumigador.posicion,
            velocidad: Vec3::X * fumigador.velocidad_lateral(),
            radio: RADIO_DEL_FUMIGADOR,
        })
    }

    #[cfg(test)]
    pub fn posiciones(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fumigadores.iter().map(|fumigador| fumigador.posicion)
    }

    #[cfg(test)]
    pub fn nubes_de(&self, origen: u32) -> usize {
        self.nubes.cuantas_de(origen)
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
            PROFUNDIDAD_DEL_FUMIGADOR,
        );
        self.lanzados += 1;
        self.fumigadores.push(Fumigador {
            posicion,
            sentido,
            vida: VIDA_DEL_FUMIGADOR,
            espera_de_nube: 0.0,
            reloj: 0.0,
            destello: 0.0,
            escapa_avisado: false,
            origen: self.lanzados,
        });
    }
}
