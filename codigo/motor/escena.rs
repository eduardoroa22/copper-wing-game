use glam::{Mat4, Vec3};

use super::malla::Instancia;
use super::resalte::Resalte;
use super::resplandor::Resplandor;
use super::{Camara, Texto};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct IdModelo(pub(super) usize);

pub struct Ambiente {
    pub direccion_de_luz: Vec3,
    pub color_de_niebla: Vec3,
    pub distancia_de_niebla: f32,
}

impl Default for Ambiente {
    fn default() -> Self {
        Self {
            direccion_de_luz: Vec3::Y,
            color_de_niebla: Vec3::ONE,
            distancia_de_niebla: 1000.0,
        }
    }
}

#[derive(Default)]
pub struct Interfaz {
    pub avisos_de_borde: [f32; 4],
    pub destello: f32,
    pub barra: f32,
    pub segmentos_de_barra: u32,
    pub barra_secundaria: f32,
    pub alerta_secundaria: bool,
    pub reservas: [(f32, u32); 2],
    pub barra_superior: f32,
    pub marcador: u32,
    pub marcador_secundario: u32,
    pub oculta_indicadores: bool,
    pub velo: [f32; 4],
    pub marco_de_retrato: Option<([f32; 4], [f32; 3])>,
    pub franjas_de_cine: f32,
}

pub struct Retrato {
    pub modelo: IdModelo,
    pub transformacion: Mat4,
    pub camara: Camara,
    pub marco: [f32; 4],
}

#[derive(Default)]
pub struct Escena {
    pub camara: Camara,
    pub ambiente: Ambiente,
    pub interfaz: Interfaz,
    pub retrato: Option<Retrato>,
    textos: Vec<Texto>,
    instancias: Vec<(IdModelo, Instancia)>,
    resplandores: Vec<Resplandor>,
}

impl Escena {
    pub fn vaciar(&mut self) {
        self.instancias.clear();
        self.resplandores.clear();
        self.textos.clear();
        self.retrato = None;
    }

    pub fn escribir(&mut self, texto: Texto) {
        self.textos.push(texto);
    }

    pub fn textos(&self) -> &[Texto] {
        &self.textos
    }

    pub fn agregar(&mut self, modelo: IdModelo, transformacion: Mat4) {
        self.agregar_resaltado(modelo, transformacion, Resalte::NEUTRO);
    }

    pub fn agregar_resaltado(&mut self, modelo: IdModelo, transformacion: Mat4, resalte: Resalte) {
        self.instancias
            .push((modelo, Instancia::nueva(transformacion, resalte)));
    }

    pub fn agregar_varios(
        &mut self,
        modelo: IdModelo,
        transformaciones: impl Iterator<Item = Mat4>,
    ) {
        self.agregar_varios_resaltados(modelo, transformaciones, Resalte::NEUTRO);
    }

    pub fn agregar_varios_resaltados(
        &mut self,
        modelo: IdModelo,
        transformaciones: impl Iterator<Item = Mat4>,
        resalte: Resalte,
    ) {
        self.instancias.extend(
            transformaciones
                .map(|transformacion| (modelo, Instancia::nueva(transformacion, resalte))),
        );
    }

    pub fn agregar_resplandor(&mut self, resplandor: Resplandor) {
        self.resplandores.push(resplandor);
    }

    pub fn agregar_resplandores(&mut self, resplandores: impl Iterator<Item = Resplandor>) {
        self.resplandores.extend(resplandores);
    }

    pub fn resplandores(&self) -> &[Resplandor] {
        &self.resplandores
    }

    pub fn instancias_de(&self, modelo: IdModelo) -> Vec<Instancia> {
        self.instancias
            .iter()
            .filter(|(id, _)| *id == modelo)
            .map(|(_, instancia)| *instancia)
            .collect()
    }
}
