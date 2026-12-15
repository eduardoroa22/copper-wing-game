use glam::{Mat4, Vec3};

use super::presa::Presa;
use crate::juego::amenazas::Baja;
use crate::juego::coreografia::Actitud;
use crate::juego::escudo::{Escudo, Golpe};
use crate::juego::piezas::{
    DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello,
};
use crate::juego::sucesos::Suceso;
use crate::utilidades::{factor_de_suavizado, girar_hacia};

const VIDA: u32 = 14;
const TAMANIO: f32 = 14.0;
pub const RADIO: f32 = 6.4;
const DISTANCIA: f32 = 70.0;
const RAPIDEZ: f32 = 50.0;
const AGILIDAD: f32 = 1.8;
const RADIO_DEL_CHOQUE: f32 = 4.6;
const DISTANCIA_DE_RESPETO: f32 = 85.0;
const FUERZA_DE_RESPETO: f32 = 120.0;
const GIRO: f32 = 0.62;
const ESPERA_ENTRE_TIROS: f32 = 2.6;
const RAPIDEZ_DEL_TIRO: f32 = 88.0;
const RAPIDEZ_DE_RETIRADA: f32 = 70.0;
const DURACION_DE_LA_RETIRADA: f32 = 5.0;

struct Acorazada {
    lugar: Vec3,
    velocidad: Vec3,
    rumbo: Vec3,
    actitud: Actitud,
    escudo: Escudo,
    vida: u32,
    destello: f32,
    espera: f32,
    retirada: Option<f32>,
}

#[derive(Default)]
pub struct Acorazadas {
    lista: Vec<Acorazada>,
}

impl Acorazadas {
    pub fn soltar(&mut self, lugar: Vec3, presa: Vec3) {
        let rumbo = (presa - lugar).normalize_or(Vec3::Z);
        self.lista.push(Acorazada {
            lugar,
            velocidad: rumbo * RAPIDEZ,
            rumbo,
            actitud: Actitud::hacia(rumbo),
            escudo: Escudo::default(),
            vida: VIDA,
            destello: 0.0,
            espera: ESPERA_ENTRE_TIROS,
            retirada: None,
        });
    }

    pub fn retirar(&mut self) {
        for acorazada in &mut self.lista {
            acorazada.retirada.get_or_insert(DURACION_DE_LA_RETIRADA);
        }
    }

    pub fn actualizar(&mut self, presa: &mut Presa, delta: f32) {
        for acorazada in &mut self.lista {
            apagar_destello(&mut acorazada.destello, delta);
            acorazada.escudo.apagar(delta);
            if presa.esta_atrapado(acorazada.lugar) {
                continue;
            }
            acorazada.volar(presa, delta);
            acorazada.espera -= delta;
            let puede = presa.ve(acorazada.lugar) && acorazada.retirada.is_none();
            if acorazada.espera <= 0.0 && puede {
                acorazada.espera = ESPERA_ENTRE_TIROS;
                let boca = acorazada.lugar + acorazada.rumbo * RADIO;
                presa.tirar_desde(boca, RAPIDEZ_DEL_TIRO);
            }
        }
        self.lista
            .retain(|acorazada| acorazada.retirada.is_none_or(|restante| restante > 0.0));
    }

    pub fn apartar(&mut self, salida: impl Fn(Vec3) -> Option<Vec3>) {
        for acorazada in &mut self.lista {
            acorazada.lugar += salida(acorazada.lugar).unwrap_or_default();
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.la_que_toca(punto, radio)?;
        let acorazada = &mut self.lista[indice];
        let desde_el_centro = punto - acorazada.lugar;
        let danio = match acorazada
            .escudo
            .golpear(acorazada.rumbo, desde_el_centro, radio)
        {
            Golpe::Rebota => {
                return Some(Baja {
                    lugar: punto,
                    suceso: Suceso::CascoBlindado,
                });
            }
            Golpe::LoRompe => {
                return Some(Baja {
                    lugar: acorazada.lugar + acorazada.rumbo * RADIO,
                    suceso: Suceso::EscudoRoto,
                });
            }
            Golpe::Entra(danio) => danio,
        };
        acorazada.vida = acorazada.vida.saturating_sub(danio);
        acorazada.destello = DURACION_DEL_DESTELLO;
        if acorazada.vida > 0 {
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.lista.swap_remove(indice).lugar,
            suceso: Suceso::EmpacadoraDerribada,
        })
    }

    pub fn choca_con(&self, punto: Vec3, radio: f32) -> Option<Vec3> {
        self.lista
            .iter()
            .map(|acorazada| acorazada.lugar)
            .find(|lugar| lugar.distance(punto) <= RADIO_DEL_CHOQUE + radio)
    }

    pub fn cuantas(&self) -> usize {
        self.lista.len()
    }

    pub fn blancos(&self) -> impl Iterator<Item = (Vec3, Vec3, f32)> + '_ {
        self.lista
            .iter()
            .map(|acorazada| (acorazada.lugar, acorazada.velocidad, RADIO))
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for acorazada in &self.lista {
            let forma = Mat4::from_scale_rotation_translation(
                Vec3::splat(TAMANIO),
                acorazada.actitud.rotacion(),
                acorazada.lugar,
            );
            let fuerza = fuerza_del_destello(acorazada.destello);
            piezas.push((Pieza::Empacadora, forma, fuerza));
            acorazada.escudo.agregar_pieza(forma, 0.0, piezas);
        }
    }

    fn la_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        self.lista
            .iter()
            .position(|acorazada| acorazada.lugar.distance(punto) <= RADIO + radio)
    }
}

impl Acorazada {
    fn hacerse_a_un_lado(&self, presa: &Presa, hacia: Vec3) -> Vec3 {
        let cercania = 1.0 - hacia.length() / DISTANCIA_DE_RESPETO;
        let rumbo = presa.marco.rumbo();
        if cercania <= 0.0 || rumbo.dot(hacia) > 0.0 {
            return Vec3::ZERO;
        }
        let al_lado = -hacia + rumbo * rumbo.dot(hacia);
        al_lado.normalize_or(Vec3::Y) * FUERZA_DE_RESPETO * cercania
    }

    fn volar(&mut self, presa: &Presa, delta: f32) {
        let hacia = presa.lugar - self.lugar;
        let deseada = if let Some(restante) = &mut self.retirada {
            *restante -= delta;
            Vec3::Y * RAPIDEZ_DE_RETIRADA
        } else {
            let sobra = hacia.length() - DISTANCIA;
            let acercarse =
                (hacia.normalize_or(self.rumbo) * sobra * 0.6).clamp_length_max(RAPIDEZ);
            acercarse + self.hacerse_a_un_lado(presa, hacia)
        };
        self.velocidad += (deseada - self.velocidad) * factor_de_suavizado(AGILIDAD, delta);
        self.lugar += self.velocidad * delta;
        self.rumbo = girar_hacia(self.rumbo, hacia, GIRO * delta);
        self.actitud.seguir(self.rumbo, 0.0, delta);
    }
}
