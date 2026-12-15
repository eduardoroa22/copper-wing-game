use glam::{Vec2, Vec3};

use super::amenazas::{Baja, Blanco};
use super::coreografia::Lado;
use super::desgranadoras::Desgranadoras;
use super::empacadoras::Empacadoras;
use super::pacas::Pacas;
use super::piezas::Piezas;
use super::proyectiles::Proyectiles;
use super::sucesos::Suceso;
use super::tolvas::Tolvas;
use super::trampa::Trampa;
use crate::motor::Resplandor;

pub struct Flota {
    desgranadoras: Desgranadoras,
    empacadoras: Empacadoras,
    pacas: Pacas,
    tolvas: Tolvas,
}

pub struct Maniobras<'a> {
    pub delta: f32,
    pub avance: f32,
    pub objetivo: Vec2,
    pub disparos: &'a mut Proyectiles,
    pub trampa: Option<Trampa>,
    pub sueltas: &'a mut Vec<Vec3>,
    pub sucesos: &'a mut Vec<Suceso>,
}

impl Flota {
    pub fn nueva() -> Self {
        Self {
            desgranadoras: Desgranadoras::nuevas(),
            empacadoras: Empacadoras::nuevas(),
            pacas: Pacas::default(),
            tolvas: Tolvas::default(),
        }
    }

    pub fn lanzar_desgranadoras(
        &mut self,
        lado: Lado,
        pareja: bool,
        objetivo: Vec2,
        armadas: bool,
    ) {
        self.desgranadoras.lanzar(lado, pareja, objetivo, armadas);
    }

    pub fn lanzar_empacadora(&mut self, lado: Lado, objetivo: Vec2, armada: bool) {
        self.empacadoras.lanzar(lado, objetivo, armada);
    }

    pub fn lanzar_tolva(&mut self, objetivo: Vec2, sueltas: usize) {
        self.tolvas.lanzar(objetivo, sueltas);
    }

    pub fn vaciar(&mut self) {
        self.desgranadoras.vaciar();
        self.empacadoras.vaciar();
        self.pacas.vaciar();
        self.tolvas.vaciar();
    }

    pub fn actualizar(&mut self, maniobras: Maniobras) {
        let Maniobras {
            delta,
            avance,
            objetivo,
            disparos,
            trampa,
            sueltas,
            sucesos,
        } = maniobras;
        self.desgranadoras
            .actualizar(delta, avance, objetivo, disparos, trampa);
        self.empacadoras
            .actualizar(delta, avance, objetivo, &mut self.pacas, trampa);
        self.pacas.actualizar(delta, trampa);
        self.tolvas.actualizar(delta, objetivo, sueltas, sucesos);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        self.tolvas
            .recibir_disparo(punto, radio)
            .or_else(|| self.desgranadoras.recibir_disparo(punto, radio))
            .or_else(|| self.empacadoras.recibir_disparo(punto, radio))
            .or_else(|| self.pacas.recibir_disparo(punto, radio))
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        self.desgranadoras
            .embestir(lugar, radio)
            .or_else(|| self.pacas.embestir(lugar, radio))
            .or_else(|| self.empacadoras.embestir(lugar, radio))
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        self.desgranadoras.agregar_piezas(piezas);
        self.empacadoras.agregar_piezas(piezas);
        self.pacas.agregar_piezas(piezas);
        self.tolvas.agregar_piezas(piezas);
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.empacadoras.balizas().chain(self.tolvas.balizas())
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.tolvas.humo()
    }

    pub fn puntos_debiles(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.empacadoras.puntos_debiles()
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.desgranadoras
            .blancos()
            .chain(self.empacadoras.blancos())
            .chain(self.pacas.blancos())
            .chain(self.tolvas.blancos())
    }

    #[cfg(test)]
    pub fn peligros(&self) -> impl Iterator<Item = (Vec3, f32)> + '_ {
        self.desgranadoras
            .peligros()
            .chain(self.empacadoras.peligros())
            .chain(self.pacas.peligros())
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        self.desgranadoras
            .aviso_trasero()
            .or_else(|| self.empacadoras.aviso_trasero())
            .or_else(|| self.tolvas.aviso_trasero())
    }
}
