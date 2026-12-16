use glam::{Mat4, Vec2, Vec3};

use super::agua::Agua;
use super::animacion::Actuacion;
use super::cielo::Cielo;
use super::cinta::Cinta;
use super::ilustracion::{Astro, Ilustracion};
use super::malla::Instancia;
use super::pluma::Pluma;
use super::radar::Radar;
use super::resalte::Resalte;
use super::resplandor::Resplandor;
use super::superposiciones::{Mira, Secuestro};
use super::tablero::Recuadro;
use super::{Camara, Texto};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct IdModelo(pub(super) usize);

pub struct Ambiente {
    pub direccion_de_luz: Vec3,
    pub color_de_niebla: Vec3,
    pub distancia_de_niebla: f32,
    pub tormenta: f32,
    pub banco_de_niebla: f32,
    pub interior: f32,
    pub cielo: Cielo,
    pub agua: Option<Agua>,
}

impl Default for Ambiente {
    fn default() -> Self {
        Self {
            direccion_de_luz: Vec3::Y,
            color_de_niebla: Vec3::ONE,
            distancia_de_niebla: 1000.0,
            tormenta: 0.0,
            banco_de_niebla: 0.0,
            interior: 0.0,
            cielo: Cielo::default(),
            agua: None,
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
    pub transmision: Option<Transmision>,
    pub panel: Option<Panel>,
    pub franjas_de_cine: f32,
    pub mira: Option<Mira>,
    pub bruma: f32,
    pub flanco: f32,
    pub altura_del_flanco: f32,
    pub retaguardia: f32,
    pub lado_de_retaguardia: f32,
    pub secuestro: Option<Secuestro>,
    pub lineas_de_velocidad: f32,
    pub calor_ambiental: f32,
    pub tiempo_de_efectos: f32,
    pub radar: Option<Radar>,
}

const CENTRO_DEL_RENGLON: f32 = 0.6;

impl Interfaz {
    pub fn resaltar_renglon(&mut self, techo: f32, alto: f32) {
        if let Some(panel) = &mut self.panel {
            panel.resaltado = Some(techo - alto * CENTRO_DEL_RENGLON);
        }
    }
}

pub struct Transmision {
    pub caja: Recuadro,
    pub retrato: Recuadro,
    pub placa: Recuadro,
    pub color: [f32; 3],
    pub tiempo: f32,
    pub con_lamina: bool,
    pub interferencia: f32,
}

pub struct Panel {
    pub centro: Vec2,
    pub medio_tamanio: Vec2,
    pub resaltado: Option<f32>,
}

pub struct Retrato {
    pub modelo: IdModelo,
    pub transformacion: Mat4,
    pub actuacion: Option<Actuacion>,
    pub camara: Camara,
    pub marco: Recuadro,
}

pub struct Animado {
    pub modelo: IdModelo,
    pub instancia: Instancia,
    pub actuacion: Actuacion,
}

#[derive(Default)]
pub struct Escena {
    pub camara: Camara,
    pub ambiente: Ambiente,
    pub interfaz: Interfaz,
    pub retrato: Option<Retrato>,
    pub astro: Option<Astro>,
    ilustraciones: Vec<Ilustracion>,
    textos: Vec<Texto>,
    instancias: Vec<(IdModelo, Instancia)>,
    animados: Vec<Animado>,
    resplandores: Vec<Resplandor>,
    cintas: Vec<Cinta>,
    plumas: Vec<Pluma>,
}

impl Escena {
    pub fn vaciar(&mut self) {
        self.instancias.clear();
        self.animados.clear();
        self.resplandores.clear();
        self.cintas.clear();
        self.plumas.clear();
        self.textos.clear();
        self.retrato = None;
        self.astro = None;
        self.ilustraciones.clear();
    }

    pub fn mostrar(&mut self, ilustracion: Ilustracion) {
        self.ilustraciones.push(ilustracion);
    }

    pub fn quitar_ilustraciones(&mut self) {
        self.ilustraciones.clear();
    }

    pub fn ilustraciones(&self) -> &[Ilustracion] {
        &self.ilustraciones
    }

    pub fn borrar_textos(&mut self) {
        self.textos.clear();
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

    pub fn agregar_animado(
        &mut self,
        modelo: IdModelo,
        transformacion: Mat4,
        actuacion: Actuacion,
    ) {
        self.animados.push(Animado {
            modelo,
            instancia: Instancia::nueva(transformacion, Resalte::NEUTRO),
            actuacion,
        });
    }

    pub fn animados(&self) -> &[Animado] {
        &self.animados
    }

    pub fn animados_de(&self, modelo: IdModelo) -> impl Iterator<Item = Instancia> {
        self.animados
            .iter()
            .filter(move |animado| animado.modelo == modelo)
            .map(|animado| animado.instancia)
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

    pub fn agregar_cinta(&mut self, cinta: Cinta) {
        self.cintas.push(cinta);
    }

    pub fn cintas(&self) -> &[Cinta] {
        &self.cintas
    }

    pub fn agregar_pluma(&mut self, pluma: Pluma) {
        self.plumas.push(pluma);
    }

    pub fn plumas(&self) -> &[Pluma] {
        &self.plumas
    }

    pub fn instancias_de(&self, modelo: IdModelo) -> Vec<Instancia> {
        self.instancias
            .iter()
            .filter(|(id, _)| *id == modelo)
            .map(|(_, instancia)| *instancia)
            .collect()
    }
}
