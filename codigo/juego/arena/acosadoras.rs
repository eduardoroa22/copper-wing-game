use glam::{Mat4, Vec3};

use super::presa::Presa;
use crate::juego::amenazas::Baja;
use crate::juego::coreografia::Actitud;
use crate::juego::piezas::{
    DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello,
};
use crate::juego::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::{factor_de_suavizado, girar_hacia};

const VIDA: u32 = 8;
const TAMANIO: f32 = 7.0;
pub const RADIO: f32 = 3.0;
const DISTANCIA_A_LA_COLA: f32 = 46.0;
const DISTANCIA_AL_PASARSE: f32 = 58.0;
const ALTURA_SOBRE_LA_COLA: f32 = 4.0;
const ALCANCE_DE_LA_COLA: f32 = 95.0;
const RAPIDEZ_DE_CAZA: f32 = 82.0;
const RAPIDEZ_DE_FRENTE: f32 = 44.0;
const AGILIDAD: f32 = 2.4;
const GIRO: f32 = 3.0;
const TIEMPO_PASADA: f32 = 4.2;
const DISTANCIA_DE_RESPETO: f32 = 70.0;
const FUERZA_DE_RESPETO: f32 = 240.0;
const TIEMPO_EN_LA_COLA: f32 = 8.0;
const PACIENCIA: f32 = 45.0;
const ESPERA_ENTRE_RAFAGAS: f32 = 3.4;
const AVISO: f32 = 0.9;
const TIROS: u32 = 2;
const CADENCIA: f32 = 0.16;
const RAPIDEZ_DEL_TIRO: f32 = 118.0;
const RAPIDEZ_DE_RETIRADA: f32 = 90.0;
const DURACION_DE_LA_RETIRADA: f32 = 4.0;
const ROJO: [f32; 4] = [1.4, 0.12, 0.05, 0.6];
const CENTRO_CLARO: [f32; 3] = [1.0, 0.85, 0.7];

struct Acosadora {
    lugar: Vec3,
    velocidad: Vec3,
    rumbo: Vec3,
    actitud: Actitud,
    vida: u32,
    destello: f32,
    espera: f32,
    tiros: u32,
    pasada_de_largo: f32,
    retirada: Option<f32>,
    en_la_cola: f32,
    edad: f32,
}

#[derive(Default)]
pub struct Acosadoras {
    lista: Vec<Acosadora>,
}

impl Acosadoras {
    pub fn soltar(&mut self, lugar: Vec3, presa: Vec3) {
        let rumbo = (presa - lugar).normalize_or(Vec3::NEG_Z);
        self.lista.push(Acosadora {
            lugar,
            velocidad: rumbo * RAPIDEZ_DE_CAZA,
            rumbo,
            actitud: Actitud::hacia(rumbo),
            vida: VIDA,
            destello: 0.0,
            espera: ESPERA_ENTRE_RAFAGAS,
            tiros: 0,
            pasada_de_largo: 0.0,
            retirada: None,
            en_la_cola: 0.0,
            edad: 0.0,
        });
    }

    pub fn retirar(&mut self) {
        for acosadora in &mut self.lista {
            acosadora.retirada.get_or_insert(DURACION_DE_LA_RETIRADA);
        }
    }

    pub fn actualizar(&mut self, presa: &mut Presa, delta: f32, sucesos: &mut Vec<Suceso>) {
        for acosadora in &mut self.lista {
            apagar_destello(&mut acosadora.destello, delta);
            if presa.esta_atrapado(acosadora.lugar) {
                continue;
            }
            acosadora.volar(presa, delta, sucesos);
            acosadora.tirar(presa, delta);
        }
        self.lista
            .retain(|acosadora| acosadora.retirada.is_none_or(|restante| restante > 0.0));
    }

    pub fn apartar(&mut self, salida: impl Fn(Vec3) -> Option<Vec3>) {
        for acosadora in &mut self.lista {
            acosadora.lugar += salida(acosadora.lugar).unwrap_or_default();
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.la_que_toca(punto, radio)?;
        let acosadora = &mut self.lista[indice];
        acosadora.vida = acosadora.vida.saturating_sub(1);
        acosadora.destello = DURACION_DEL_DESTELLO;
        if acosadora.vida > 0 {
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.lista.swap_remove(indice).lugar,
            suceso: Suceso::DesgranadoraDerribada,
        })
    }

    pub fn embestir(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self.la_que_toca(punto, radio)?;
        Some(self.lista.swap_remove(indice).lugar)
    }

    pub fn cuantas(&self) -> usize {
        self.lista.len()
    }

    pub fn blancos(&self) -> impl Iterator<Item = (Vec3, Vec3, f32)> + '_ {
        self.lista
            .iter()
            .map(|acosadora| (acosadora.lugar, acosadora.velocidad, RADIO))
    }

    pub fn apuntando(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.lista
            .iter()
            .filter(|acosadora| acosadora.va_a_tirar())
            .map(|acosadora| acosadora.lugar)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        piezas.extend(self.lista.iter().map(|acosadora| {
            let forma = Mat4::from_scale_rotation_translation(
                Vec3::splat(TAMANIO),
                acosadora.actitud.rotacion(),
                acosadora.lugar,
            );
            let fuerza = fuerza_del_destello(acosadora.destello);
            (Pieza::Desgranadora, forma, fuerza)
        }));
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista
            .iter()
            .filter(|acosadora| acosadora.va_a_tirar())
            .map(|acosadora| {
                let carga = 1.0 - (acosadora.espera / AVISO).clamp(0.0, 1.0);
                let lugar = acosadora.lugar + acosadora.rumbo * RADIO;
                Resplandor::redondo(lugar, 1.5 + 2.5 * carga, ROJO).con_nucleo(CENTRO_CLARO, 0.3)
            })
    }

    fn la_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        self.lista
            .iter()
            .position(|acosadora| acosadora.lugar.distance(punto) <= RADIO + radio)
    }
}

impl Acosadora {
    fn va_a_tirar(&self) -> bool {
        self.espera < AVISO && self.pasada_de_largo <= 0.0 && self.retirada.is_none()
    }

    fn volar(&mut self, presa: &Presa, delta: f32, sucesos: &mut Vec<Suceso>) {
        if let Some(restante) = &mut self.retirada {
            *restante -= delta;
            let subida = Vec3::Y * RAPIDEZ_DE_RETIRADA;
            self.velocidad = self.velocidad.lerp(subida, factor_de_suavizado(2.0, delta));
            self.desplazarse(self.velocidad, delta);
            return;
        }
        let rumbo = presa.marco.rumbo();
        let hacia_la_presa = presa.lugar - self.lugar;
        let va_detras = rumbo.dot(hacia_la_presa) > 0.0;
        let cerca = hacia_la_presa.length() < ALCANCE_DE_LA_COLA;
        self.pasada_de_largo -= delta;
        self.edad += delta;
        if self.edad >= PACIENCIA {
            self.retirada = Some(DURACION_DE_LA_RETIRADA);
        }
        let acosa = va_detras && cerca && self.pasada_de_largo <= 0.0;
        self.en_la_cola = if acosa { self.en_la_cola + delta } else { 0.0 };
        if acosa && self.en_la_cola >= TIEMPO_EN_LA_COLA {
            self.pasada_de_largo = TIEMPO_PASADA;
            self.tiros = 0;
        } else if acosa && presa.hace_sacacorchos {
            self.pasada_de_largo = TIEMPO_PASADA;
            self.espera = ESPERA_ENTRE_RAFAGAS;
            self.tiros = 0;
            sucesos.push(Suceso::DesgranadoraPasadaDeLargo);
        }
        let se_paso = self.pasada_de_largo > 0.0;
        let puesto = if se_paso {
            let a_un_lado = rumbo.cross(Vec3::Y) * if va_detras { 14.0 } else { 0.0 };
            presa.lugar + rumbo * DISTANCIA_AL_PASARSE + a_un_lado + Vec3::Y * 2.0
        } else {
            presa.lugar - rumbo * DISTANCIA_A_LA_COLA + Vec3::Y * ALTURA_SOBRE_LA_COLA
        };
        let tope = if se_paso {
            RAPIDEZ_DE_CAZA + presa.velocidad.length()
        } else if va_detras {
            RAPIDEZ_DE_CAZA
        } else {
            RAPIDEZ_DE_FRENTE
        };
        let deseada = ((puesto - self.lugar) * 1.6 + presa.velocidad).clamp_length_max(tope)
            + self.esquivar_a(presa, hacia_la_presa);
        self.velocidad += (deseada - self.velocidad) * factor_de_suavizado(AGILIDAD, delta);
        let mira = if se_paso { rumbo } else { hacia_la_presa };
        self.desplazarse(mira, delta);
    }

    fn esquivar_a(&self, presa: &Presa, hacia_la_presa: Vec3) -> Vec3 {
        let cercania = 1.0 - hacia_la_presa.length() / DISTANCIA_DE_RESPETO;
        if cercania <= 0.0 {
            return Vec3::ZERO;
        }
        let choque = (self.velocidad - presa.velocidad).normalize_or(self.rumbo);
        let al_lado = -hacia_la_presa + choque * hacia_la_presa.dot(choque);
        al_lado.normalize_or(Vec3::Y) * FUERZA_DE_RESPETO * cercania
    }

    fn desplazarse(&mut self, mira: Vec3, delta: f32) {
        self.lugar += self.velocidad * delta;
        self.rumbo = girar_hacia(self.rumbo, mira, GIRO * delta);
        self.actitud.seguir(self.rumbo, 0.0, delta);
    }

    fn tirar(&mut self, presa: &mut Presa, delta: f32) {
        let hacia = (presa.lugar - self.lugar).normalize_or(self.rumbo);
        let a_tiro = presa.lugar.distance(self.lugar) < ALCANCE_DE_LA_COLA
            && self.rumbo.dot(hacia) > 0.9
            && !presa.hay_tregua;
        if self.pasada_de_largo > 0.0 || !a_tiro || self.retirada.is_some() {
            self.espera = self.espera.max(AVISO);
            return;
        }
        self.espera -= delta;
        if self.espera <= 0.0 {
            presa.tirar_desde(self.lugar, RAPIDEZ_DEL_TIRO);
            self.tiros += 1;
            self.espera = if self.tiros < TIROS {
                CADENCIA
            } else {
                self.tiros = 0;
                ESPERA_ENTRE_RAFAGAS
            };
        }
    }
}
