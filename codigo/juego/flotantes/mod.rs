mod achicadora;
mod chorro;
mod marcha;
#[cfg(test)]
mod pruebas;
mod trasplantadora;

use glam::{Vec2, Vec3};

use self::achicadora::{Achicadora, METROS_QUE_ACHICA};
use self::chorro::Chorro;
use self::trasplantadora::Trasplantadora;
use super::amenazas::{Baja, Blanco};
use super::minas::Minas;
use super::piezas::Piezas;
use super::sucesos::Suceso;
use super::trampa::Trampa;
use crate::motor::Resplandor;

const CALMA_TRAS_ESCAPAR: f32 = 5.0;

#[derive(Default)]
pub struct Flotantes {
    trasplantadoras: Vec<Trasplantadora>,
    achicadoras: Vec<Achicadora>,
    chorros: Vec<Chorro>,
    nivel: f32,
    sequia: f32,
}

pub struct Faena<'a> {
    pub delta: f32,
    pub avance: f32,
    pub trampa: Option<Trampa>,
    pub minas: &'a mut Minas,
    pub sucesos: &'a mut Vec<Suceso>,
}

impl Flotantes {
    pub fn flotar_en(&mut self, nivel: f32) {
        self.nivel = nivel;
    }

    pub fn lanzar_trasplantadora(&mut self, objetivo: Vec2) {
        self.trasplantadoras
            .push(Trasplantadora::nueva(objetivo.x, self.nivel));
    }

    pub fn lanzar_achicadora(&mut self, objetivo: Vec2) {
        self.achicadoras
            .push(Achicadora::nueva(objetivo.x, self.nivel));
    }

    pub fn vaciar(&mut self) {
        *self = Self {
            nivel: self.nivel,
            ..Self::default()
        };
    }

    pub fn actualizar(&mut self, faena: Faena) {
        let Faena {
            delta,
            avance,
            trampa,
            minas,
            sucesos,
        } = faena;
        for maquina in &mut self.trasplantadoras {
            if maquina.actualizar(self.nivel, delta, trampa, minas) {
                sucesos.push(Suceso::MinasSembradas);
            }
        }
        self.sequia = (self.sequia - delta).max(0.0);
        for bomba in &mut self.achicadoras {
            if bomba.actualizar(self.nivel, delta, trampa) {
                sucesos.push(Suceso::AchicadoraBombea);
            }
            if bomba.bombea() {
                self.sequia = CALMA_TRAS_ESCAPAR;
            }
        }
        for chorro in &mut self.chorros {
            chorro.actualizar(self.nivel, avance, delta);
        }
        self.trasplantadoras.retain(|maquina| !maquina.termino());
        self.achicadoras.retain(|bomba| !bomba.termino());
        self.chorros.retain(|chorro| !chorro.se_agoto());
    }

    pub fn metros_achicados(&self) -> f32 {
        if self.sequia > 0.0 {
            METROS_QUE_ACHICA
        } else {
            0.0
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let baja = self
            .achicadoras
            .iter_mut()
            .filter(|bomba| !bomba.esta_rota())
            .find_map(|bomba| bomba.recibir_disparo(punto, radio))
            .or_else(|| {
                self.trasplantadoras
                    .iter_mut()
                    .filter(|maquina| !maquina.esta_rota())
                    .find_map(|maquina| maquina.recibir_disparo(punto, radio))
            })?;
        if baja.suceso == Suceso::AchicadoraRota {
            self.sequia = 0.0;
            self.chorros.push(Chorro::en(baja.lugar));
        }
        Some(baja)
    }

    pub fn puntos_del_chorro(&self) -> Vec<(Vec3, f32)> {
        self.chorros
            .iter()
            .flat_map(Chorro::puntos_que_golpea)
            .collect()
    }

    pub fn moja_a(&mut self, nave: Vec2) -> bool {
        self.chorros.iter_mut().any(|chorro| chorro.moja_a(nave))
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        self.trasplantadoras
            .iter()
            .for_each(|maquina| maquina.agregar_piezas(piezas));
        self.achicadoras
            .iter()
            .for_each(|bomba| bomba.agregar_piezas(piezas));
    }

    pub fn brillos(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.achicadoras
            .iter()
            .flat_map(|bomba| bomba.brillos(self.nivel))
            .chain(self.trasplantadoras.iter().flat_map(Trasplantadora::luces))
            .chain(self.chorros.iter().flat_map(Chorro::brillos))
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        let bombas = self.achicadoras.iter().filter(|bomba| !bomba.esta_rota());
        let maquinas = self
            .trasplantadoras
            .iter()
            .filter(|maquina| !maquina.esta_rota());
        bombas
            .map(Achicadora::blanco)
            .chain(maquinas.map(Trasplantadora::blanco))
    }
}
