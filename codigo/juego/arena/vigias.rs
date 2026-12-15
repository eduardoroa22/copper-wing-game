use glam::Vec3;

use super::presa::Presa;
use crate::juego::amenazas::Baja;
use crate::juego::escenario::{
    ALTURA_DE_LA_CABEZA, RADIO_DE_LA_CABEZA, baliza_del_espantapajaros, boca_del_espantapajaros,
    forma_del_espantapajaros,
};
use crate::juego::piezas::{
    DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello,
};
use crate::juego::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const VIDA: u32 = 4;
const ESPERA_MINIMA: f32 = 2.6;
const ESPERA_MAXIMA: f32 = 4.2;
const AVISO_ANTES_DEL_TIRO: f32 = 0.8;
const VELOCIDAD_DEL_TIRO: f32 = 95.0;
const HOLGURA: f32 = 0.6;
const RADIO_DE_LA_BALIZA: f32 = 2.4;
const COLOR_DE_LA_BALIZA: [f32; 4] = [1.3, 0.08, 0.04, 0.6];
const NUCLEO_DE_LA_BALIZA: [f32; 3] = [1.0, 0.85, 0.7];
const RITMO_DEL_DESTELLO: f32 = 18.0;
pub const RADIO_DEL_VIGIA: f32 = RADIO_DE_LA_CABEZA + HOLGURA;

struct Vigia {
    cabeza: Vec3,
    rumbo: f32,
    vida: u32,
    espera: f32,
    esta_apuntando: bool,
    destello: f32,
}

#[derive(Default)]
pub struct Vigias {
    lista: Vec<Vigia>,
}

impl Vigias {
    pub fn plantar(&mut self, suelo: Vec3, azar: &mut Azar) {
        self.lista.push(Vigia {
            cabeza: suelo + Vec3::Y * ALTURA_DE_LA_CABEZA,
            rumbo: 0.0,
            vida: VIDA,
            espera: azar.entre(ESPERA_MINIMA, ESPERA_MAXIMA),
            esta_apuntando: false,
            destello: 0.0,
        });
    }

    pub fn actualizar(&mut self, presa: &mut Presa, azar: &mut Azar, delta: f32) {
        for vigia in &mut self.lista {
            vigia.esta_apuntando = false;
            apagar_destello(&mut vigia.destello, delta);
            if presa.esta_atrapado(vigia.cabeza) {
                continue;
            }
            let mira = presa.lugar - vigia.cabeza;
            vigia.rumbo = mira.x.atan2(mira.z);
            vigia.espera = (vigia.espera - delta).max(0.0);
            if !presa.ve(vigia.cabeza) {
                vigia.espera = vigia.espera.max(AVISO_ANTES_DEL_TIRO);
                continue;
            }
            vigia.esta_apuntando = vigia.espera <= AVISO_ANTES_DEL_TIRO;
            if vigia.espera <= 0.0 {
                vigia.espera = azar.entre(ESPERA_MINIMA, ESPERA_MAXIMA);
                let boca = boca_del_espantapajaros(vigia.cabeza, vigia.rumbo);
                presa.tirar_desde(boca, VELOCIDAD_DEL_TIRO);
            }
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.indice_del_que_toca(punto, radio)?;
        let vigia = &mut self.lista[indice];
        vigia.vida -= 1;
        if vigia.vida > 0 {
            vigia.destello = DURACION_DEL_DESTELLO;
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.lista.swap_remove(indice).cabeza,
            suceso: Suceso::EspantapajarosDerribado,
        })
    }

    pub fn choca_con(&self, punto: Vec3, radio: f32) -> Option<Vec3> {
        self.indice_del_que_toca(punto, radio)
            .map(|indice| self.lista[indice].cabeza)
    }

    pub fn cuantos(&self) -> usize {
        self.lista.len()
    }

    pub fn cabezas(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.lista.iter().map(|vigia| vigia.cabeza)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        piezas.extend(self.lista.iter().map(|vigia| {
            (
                Pieza::Espantapajaros,
                forma_del_espantapajaros(vigia.cabeza, vigia.rumbo),
                fuerza_del_destello(vigia.destello),
            )
        }));
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista
            .iter()
            .filter(|vigia| vigia.esta_apuntando)
            .map(|vigia| {
                let pulso = 1.0 + 0.35 * (vigia.espera * RITMO_DEL_DESTELLO).sin();
                let lugar = baliza_del_espantapajaros(vigia.cabeza, vigia.rumbo);
                Resplandor::redondo(lugar, RADIO_DE_LA_BALIZA * pulso, COLOR_DE_LA_BALIZA)
                    .con_nucleo(NUCLEO_DE_LA_BALIZA, 0.3)
            })
    }

    fn indice_del_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        self.lista
            .iter()
            .position(|vigia| vigia.cabeza.distance(punto) <= RADIO_DEL_VIGIA + radio)
    }
}
