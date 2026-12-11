use glam::Vec3;

use super::aviso::AvisoAnexoTres;
use super::camara_de_carga::CamaraDeCarga;
use super::contrato::{
    ANTICIPO_DE_LA_CAMARA, ActoInterior, ChoqueInterior, DURACION_DE_SUCCION,
    DURACION_DEL_CONDUCTO, PasoDeIncursion,
};
use super::destello::{DestelloDeTransicion, Paso};
use super::fuga::FugaInterior;
use super::obstaculos::ObstaculosInteriores;
use super::succion::Succion;
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::sucesos::Suceso;
use crate::juego::tunel::{PERFIL_CAMARA, PERFIL_CONDUCTO, PERFIL_FUGA, Tunel};

pub struct Incursion {
    pub(super) acto: ActoInterior,
    pub(super) tiempo_en_acto: f32,
    pub(super) destello: DestelloDeTransicion,
    pub(super) succion: Succion,
    pub(super) obstaculos: ObstaculosInteriores,
    pub(super) camara: CamaraDeCarga,
    pub(super) fuga: FugaInterior,
    pub(super) aviso: AvisoAnexoTres,
    camara_anticipada: bool,
}

impl Incursion {
    pub fn nueva() -> Self {
        Self {
            acto: ActoInterior::Inactivo,
            tiempo_en_acto: 0.0,
            destello: DestelloDeTransicion::apagado(),
            succion: Succion::nueva(),
            obstaculos: ObstaculosInteriores::default(),
            camara: CamaraDeCarga::default(),
            fuga: FugaInterior::default(),
            aviso: AvisoAnexoTres::default(),
            camara_anticipada: false,
        }
    }

    pub fn desde_la_boca() -> Self {
        let mut incursion = Self::nueva();
        incursion.acto = ActoInterior::Conducto;
        incursion.destello.encender_tras_el_corte(Paso::Entrada);
        incursion
    }

    pub fn iniciar_succion(&mut self) {
        if self.acto == ActoInterior::Inactivo {
            self.entrar_en(ActoInterior::Succion);
            self.succion.vaciar();
        }
    }

    pub fn saltar_a(&mut self, acto: ActoInterior, tunel: &mut Tunel) {
        match acto {
            ActoInterior::Conducto => tunel.llenar(PERFIL_CONDUCTO),
            ActoInterior::Camara => {
                tunel.llenar(PERFIL_CAMARA);
                self.camara.activar();
                self.camara_anticipada = true;
            }
            ActoInterior::Fuga => {
                tunel.llenar(PERFIL_FUGA);
                self.fuga.activar();
                self.aviso.activar();
            }
            ActoInterior::Inactivo | ActoInterior::Succion => return,
        }
        self.entrar_en(acto);
    }

    pub fn actualizar(&mut self, mut paso: PasoDeIncursion, tunel: &mut Tunel) {
        self.tiempo_en_acto += paso.delta;
        match self.destello.actualizar(paso.delta) {
            Some(Paso::Entrada) => self.cruzar_la_boca(&mut paso, tunel),
            Some(Paso::Salida) => self.salir_al_cielo(&mut paso, tunel),
            None => {}
        }
        match self.acto {
            ActoInterior::Inactivo => {}
            ActoInterior::Succion => self.tragar(&paso),
            ActoInterior::Conducto => self.recorrer_el_conducto(&mut paso, tunel),
            ActoInterior::Camara => self.romper_la_camara(&mut paso, tunel),
            ActoInterior::Fuga => self.huir(&mut paso),
        }
        self.aviso.actualizar(&mut paso);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if !self.en_interior() {
            return None;
        }
        self.obstaculos
            .recibir_disparo(punto, radio)
            .or_else(|| self.camara.recibir_disparo(punto, radio))
    }

    pub fn evaluar_choque(&mut self, lugar: Vec3, radio: f32) -> Option<ChoqueInterior> {
        if !self.en_interior() {
            return None;
        }
        self.obstaculos
            .evaluar_choque(lugar, radio)
            .or_else(|| self.fuga.evaluar_choque(lugar, radio))
    }

    pub fn blancos(&self) -> impl Iterator<Item = Blanco> + '_ {
        self.obstaculos.blancos().chain(self.camara.blancos())
    }

    fn entrar_en(&mut self, acto: ActoInterior) {
        self.acto = acto;
        self.tiempo_en_acto = 0.0;
    }

    fn tragar(&mut self, paso: &PasoDeIncursion) {
        self.succion
            .actualizar(self.avance_de_la_succion(), paso.delta);
        let es_hora = self.tiempo_en_acto >= DURACION_DE_SUCCION;
        if es_hora && !self.destello.esta_encendido() {
            self.destello.encender(Paso::Entrada);
        }
    }

    fn cruzar_la_boca(&mut self, paso: &mut PasoDeIncursion, tunel: &mut Tunel) {
        self.entrar_en(ActoInterior::Conducto);
        self.succion.vaciar();
        tunel.llenar(PERFIL_CONDUCTO);
        paso.disparos.vaciar();
        paso.sucesos.push(Suceso::IncursionIniciada);
    }

    fn recorrer_el_conducto(&mut self, paso: &mut PasoDeIncursion, tunel: &mut Tunel) {
        self.obstaculos.actualizar(paso, self.tiempo_en_acto);
        let momento_de_ensanchar = DURACION_DEL_CONDUCTO - ANTICIPO_DE_LA_CAMARA;
        if !self.camara_anticipada && self.tiempo_en_acto >= momento_de_ensanchar {
            self.camara_anticipada = true;
            tunel.fijar_perfil(PERFIL_CAMARA);
        }
        if self.tiempo_en_acto >= DURACION_DEL_CONDUCTO {
            self.entrar_en(ActoInterior::Camara);
            self.camara.activar();
            paso.sucesos.push(Suceso::CamaraDeCarga);
        }
    }

    fn romper_la_camara(&mut self, paso: &mut PasoDeIncursion, tunel: &mut Tunel) {
        self.camara.actualizar(paso);
        if self.camara.esta_despejada() {
            self.entrar_en(ActoInterior::Fuga);
            self.fuga.activar();
            self.aviso.activar();
            tunel.fijar_perfil(PERFIL_FUGA);
            paso.sucesos.push(Suceso::CompuertaDeFuga);
        }
    }

    fn huir(&mut self, paso: &mut PasoDeIncursion) {
        self.fuga.actualizar(paso);
        if self.fuga.termino() && !self.destello.esta_encendido() {
            self.destello.encender(Paso::Salida);
        }
    }

    fn salir_al_cielo(&mut self, paso: &mut PasoDeIncursion, tunel: &mut Tunel) {
        tunel.vaciar();
        self.entrar_en(ActoInterior::Inactivo);
        paso.disparos.vaciar();
        paso.sucesos.push(Suceso::CosechadoraVencida);
    }
}
