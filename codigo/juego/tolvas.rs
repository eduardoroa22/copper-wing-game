use std::f32::consts::PI;

use glam::{Mat4, Quat, Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::coreografia::{AVISO_PREVIO, DISTANCIA_MINIMA_DE_PASADA};
use super::coreografia::{
    Cuerpo, EN_FILA, Estilo, Guion, Lado, Vuelo, pasar_de_largo, puesto_suelto,
};
use super::luces_de_la_cosechadora::humo_de_la_retirada;
use super::piezas::{DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello};
use super::sucesos::Suceso;
use crate::motor::Resplandor;

pub const CUERPO_DE_LA_TOLVA: Cuerpo = Cuerpo {
    tamanio: 70.0,
    medio: Vec3::new(19.0, 17.5, 35.0),
    radio: 30.0,
};

const ESTILO_SIN_COMBATE: Estilo = Estilo {
    distancia: 0.0,
    fraccion_lejos: 0.0,
    fraccion_cerca: 0.0,
    amplitud: Vec2::ZERO,
    ritmo: Vec2::ZERO,
    alabeo: 0.0,
};

const ENTRADA: f32 = 60.0;
const SALIDA: f32 = -640.0;
const RAPIDEZ: f32 = 34.0;
const MARGEN_SOBRE_LA_NAVE: f32 = 0.5;
const ANCHO_DE_LA_RUTA: f32 = 10.0;
const SUELTAS: [f32; 3] = [-90.0, -150.0, -210.0];
pub const ESCOTILLAS: [Vec3; 4] = [
    Vec3::new(0.0, -16.5, -4.0),
    Vec3::new(0.0, -16.5, -11.0),
    Vec3::new(0.0, -16.5, -18.0),
    Vec3::new(0.0, -16.5, -25.0),
];
const VIDA_DE_LA_ESCOTILLA: u32 = 3;
const RADIO_DE_LA_ESCOTILLA: f32 = 3.2;
const DURACION_DE_LA_CAIDA: f32 = 4.5;
const GRAVEDAD_DE_LA_CAIDA: f32 = 9.0;
const ALABEO_DE_LA_CAIDA: f32 = 0.35;
const COLOR_DE_LA_ESCOTILLA: [f32; 4] = [1.1, 0.7, 0.15, 0.45];
const RADIO_DEL_BRILLO: f32 = 2.6;

struct Tolva {
    vuelo: Vuelo,
    escotillas: [u32; 4],
    destellos: [f32; 4],
    sueltas_hechas: usize,
    sueltas_previstas: usize,
    caida: Option<f32>,
}

#[derive(Default)]
pub struct Tolvas {
    lista: Vec<Tolva>,
}

impl Tolva {
    fn caer(&self) -> Mat4 {
        let tiempo = self.caida.unwrap_or(0.0);
        let bajada = Vec3::NEG_Y * 0.5 * GRAVEDAD_DE_LA_CAIDA * tiempo * tiempo;
        Mat4::from_translation(bajada)
            * self.vuelo.transformacion()
            * Mat4::from_quat(Quat::from_rotation_z(ALABEO_DE_LA_CAIDA * tiempo))
    }

    fn escotilla(&self, indice: usize) -> Vec3 {
        let unidad = ESCOTILLAS[indice] / CUERPO_DE_LA_TOLVA.tamanio;
        self.caer().transform_point3(unidad)
    }

    fn escotillas_vivas(&self) -> impl Iterator<Item = usize> + '_ {
        (0..ESCOTILLAS.len()).filter(|indice| self.escotillas[*indice] > 0)
    }
}

impl Tolvas {
    pub fn lanzar(&mut self, objetivo: Vec2, sueltas: usize) {
        let altura = DISTANCIA_MINIMA_DE_PASADA + CUERPO_DE_LA_TOLVA.medio.y + MARGEN_SOBRE_LA_NAVE;
        let ancla = Vec2::new(
            objetivo.x.clamp(-ANCHO_DE_LA_RUTA, ANCHO_DE_LA_RUTA),
            objetivo.y,
        );
        let guion = Guion {
            recorrido: pasar_de_largo(Lado::Arriba, altura, ENTRADA, SALIDA, RAPIDEZ),
            ancla,
            puesto: puesto_suelto(0.0),
            formacion: EN_FILA,
            lado: Some(Vec2::Y),
            sale_al_terminar: true,
            espera: AVISO_PREVIO,
        };
        self.lista.push(Tolva {
            vuelo: Vuelo::coreografiado(guion, PI, ESTILO_SIN_COMBATE, CUERPO_DE_LA_TOLVA),
            escotillas: [VIDA_DE_LA_ESCOTILLA; 4],
            destellos: [0.0; 4],
            sueltas_hechas: 0,
            sueltas_previstas: sueltas.min(SUELTAS.len()),
            caida: None,
        });
    }

    pub fn actualizar(
        &mut self,
        delta: f32,
        objetivo: Vec2,
        sueltas: &mut Vec<Vec3>,
        sucesos: &mut Vec<Suceso>,
    ) {
        for tolva in &mut self.lista {
            tolva
                .destellos
                .iter_mut()
                .for_each(|destello| apagar_destello(destello, delta));
            tolva.vuelo.actualizar(delta, 0.0, objetivo);
            if let Some(caida) = &mut tolva.caida {
                *caida += delta;
                if *caida >= DURACION_DE_LA_CAIDA {
                    sucesos.push(Suceso::TolvaEstrellada);
                }
                continue;
            }
            let pendiente = SUELTAS.get(tolva.sueltas_hechas).copied();
            let toca_soltar = pendiente.is_some_and(|fondo| tolva.vuelo.posicion().z <= fondo);
            if toca_soltar && tolva.sueltas_hechas < tolva.sueltas_previstas {
                tolva.sueltas_hechas += 1;
                sueltas.push(tolva.escotilla(tolva.sueltas_hechas % ESCOTILLAS.len()));
            }
        }
        self.lista.retain(|tolva| {
            let cayo = tolva
                .caida
                .is_some_and(|caida| caida >= DURACION_DE_LA_CAIDA);
            !cayo && !tolva.vuelo.ha_terminado(0.0)
        });
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let alcance = RADIO_DE_LA_ESCOTILLA + radio;
        let (tolva, indice) = self
            .lista
            .iter_mut()
            .filter(|tolva| tolva.caida.is_none())
            .find_map(|tolva| {
                let indice = tolva.escotillas_vivas().find(|indice| {
                    tolva.escotilla(*indice).distance_squared(punto) <= alcance * alcance
                })?;
                Some((tolva, indice))
            })?;
        tolva.escotillas[indice] -= 1;
        tolva.destellos[indice] = DURACION_DEL_DESTELLO;
        let lugar = tolva.escotilla(indice);
        if tolva.escotillas[indice] > 0 {
            return Some(Baja {
                lugar,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        if tolva.escotillas_vivas().next().is_some() {
            return Some(Baja {
                lugar,
                suceso: Suceso::EscotillaRota,
            });
        }
        tolva.caida = Some(0.0);
        Some(Baja {
            lugar,
            suceso: Suceso::TolvaDerribada,
        })
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for tolva in self.lista.iter().filter(|tolva| tolva.vuelo.esta_activo()) {
            let destello = tolva.destellos.iter().copied().fold(0.0, f32::max);
            piezas.push((Pieza::Tolva, tolva.caer(), fuerza_del_destello(destello)));
        }
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista
            .iter()
            .filter(|tolva| tolva.vuelo.esta_activo() && tolva.caida.is_none())
            .flat_map(|tolva| {
                tolva
                    .escotillas_vivas()
                    .map(|indice| {
                        Resplandor::redondo(
                            tolva.escotilla(indice),
                            RADIO_DEL_BRILLO,
                            COLOR_DE_LA_ESCOTILLA,
                        )
                    })
                    .collect::<Vec<_>>()
            })
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista
            .iter()
            .filter_map(|tolva| {
                tolva
                    .caida
                    .map(|caida| humo_de_la_retirada(tolva.caer(), caida))
            })
            .flatten()
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.lista
            .iter()
            .filter(|tolva| tolva.vuelo.esta_activo() && tolva.caida.is_none())
            .flat_map(|tolva| {
                tolva
                    .escotillas_vivas()
                    .map(|indice| Blanco {
                        centro: tolva.escotilla(indice),
                        velocidad: tolva.vuelo.velocidad(),
                        radio: RADIO_DE_LA_ESCOTILLA,
                    })
                    .collect::<Vec<_>>()
            })
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        self.lista
            .iter()
            .find(|tolva| tolva.vuelo.avisa_por_detras())
            .map(|tolva| tolva.vuelo.posicion())
    }

    #[cfg(test)]
    pub fn vuelos(&self) -> impl Iterator<Item = &Vuelo> + '_ {
        self.lista.iter().map(|tolva| &tolva.vuelo)
    }
}
