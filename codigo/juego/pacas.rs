use glam::{Mat4, Quat, Vec3};

use super::amenazas::{Baja, Blanco};
use super::piezas::{Pieza, Piezas};
use super::sucesos::Suceso;
use super::trampa::{Trampa, atrapa};

const VELOCIDAD: f32 = 34.0;
pub const RADIO_DE_LA_PACA: f32 = 1.9;
const FORMA: Vec3 = Vec3::new(3.4, 2.2, 2.2);
const VIDA: u32 = 2;
const GIRO: f32 = 2.4;
const LIMITE_TRASERO: f32 = 20.0;
const LIMITE_DELANTERO: f32 = -600.0;

struct Paca {
    posicion: Vec3,
    velocidad: Vec3,
    vida: u32,
    giro: f32,
}

#[derive(Default)]
pub struct Pacas {
    lista: Vec<Paca>,
}

impl Pacas {
    pub fn lanzar(&mut self, origen: Vec3, destino: Vec3) {
        let rumbo = (destino - origen).normalize_or(Vec3::Z);
        self.lista.push(Paca {
            posicion: origen,
            velocidad: rumbo * VELOCIDAD,
            vida: VIDA,
            giro: 0.0,
        });
    }

    pub fn actualizar(&mut self, delta: f32, trampa: Option<Trampa>) {
        for paca in &mut self.lista {
            paca.posicion += paca.velocidad * delta;
            paca.giro += GIRO * delta;
        }
        self.lista.retain(|paca| {
            let dentro = paca.posicion.z < LIMITE_TRASERO && paca.posicion.z > LIMITE_DELANTERO;
            dentro && !atrapa(trampa, paca.posicion)
        });
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let indice = self.indice_del_que_toca(punto, radio)?;
        let paca = &mut self.lista[indice];
        paca.vida = paca.vida.saturating_sub(1);
        if paca.vida > 0 {
            return Some(Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            });
        }
        Some(Baja {
            lugar: self.lista.swap_remove(indice).posicion,
            suceso: Suceso::PacaDeshecha,
        })
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let indice = self.indice_del_que_toca(lugar, radio)?;
        Some(self.lista.swap_remove(indice).posicion)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        for paca in &self.lista {
            let giro = Quat::from_rotation_x(paca.giro) * Quat::from_rotation_y(paca.giro * 0.6);
            let forma = Mat4::from_scale_rotation_translation(FORMA, giro, paca.posicion);
            piezas.push((Pieza::Paca, forma, 0.0));
        }
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.lista.iter().map(|paca| Blanco {
            centro: paca.posicion,
            velocidad: paca.velocidad,
            radio: RADIO_DE_LA_PACA,
        })
    }

    #[cfg(test)]
    pub fn peligros(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.lista
            .iter()
            .map(|paca| (paca.posicion, RADIO_DE_LA_PACA))
    }

    fn indice_del_que_toca(&self, punto: Vec3, radio: f32) -> Option<usize> {
        let alcance = RADIO_DE_LA_PACA + radio;
        self.lista
            .iter()
            .position(|paca| paca.posicion.distance_squared(punto) <= alcance * alcance)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Pacas, VELOCIDAD};
    use crate::juego::sucesos::Suceso;
    use glam::Vec3;

    #[test]
    fn la_paca_vuela_hacia_la_nave_y_se_deshace_a_dos_disparos() {
        let mut pacas = Pacas::default();
        pacas.lanzar(Vec3::NEG_Z * 100.0, Vec3::ZERO);
        pacas.actualizar(1.0, None);
        let lugar = pacas.blancos().next().map(|blanco| blanco.centro);
        assert!(lugar.is_some_and(|lugar| (lugar.z + 100.0 - VELOCIDAD).abs() < 1.0));
        let lugar = lugar.unwrap_or_default();
        let primero = pacas.recibir_disparo(lugar, 0.5).map(|baja| baja.suceso);
        let segundo = pacas.recibir_disparo(lugar, 0.5).map(|baja| baja.suceso);
        assert_eq!(primero, Some(Suceso::ImpactoEnEnemigo));
        assert_eq!(segundo, Some(Suceso::PacaDeshecha));
        assert_eq!(pacas.blancos().count(), 0);
    }
}
