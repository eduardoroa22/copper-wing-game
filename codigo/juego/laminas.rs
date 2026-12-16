use glam::Vec2;

use super::retratos_pintados::RetratosPintados;
use crate::motor::{Almacen, Astro, Escena, IdIlustracion, Ilustracion, Recuadro};

const CENTRO_DEL_GIGANTE: Vec2 = Vec2::new(-0.64, 0.6);
const ASPECTO_DEL_LOGO: f32 = 1600.0 / 438.0;
const RADIO_DEL_GIGANTE: f32 = 0.3;
const PARALAJE_DEL_GIGANTE: f32 = 0.04;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vineta {
    Llave,
    Gafas,
    OjoAzul,
}

#[derive(Clone, Copy)]
pub struct Laminas {
    gigante_gaseoso: IdIlustracion,
    logo: Option<IdIlustracion>,
    vineta_llave: Option<IdIlustracion>,
    vineta_gafas: Option<IdIlustracion>,
    vineta_ojo_azul: Option<IdIlustracion>,
    pub retratos: RetratosPintados,
}

impl Laminas {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        Self {
            gigante_gaseoso: almacen.cargar_ilustracion("gigante_gaseoso.png"),
            logo: cargar_si_existe(almacen, "logo_ala_de_cobre.png"),
            vineta_llave: cargar_si_existe(almacen, "vineta_llave.jpg"),
            vineta_gafas: cargar_si_existe(almacen, "vineta_gafas.jpg"),
            vineta_ojo_azul: cargar_si_existe(almacen, "vineta_ojo_azul.jpg"),
            retratos: RetratosPintados::cargar(almacen),
        }
    }

    pub fn poner_gigante_gaseoso(&self, escena: &mut Escena, ajuste: Vec2) {
        escena.astro = Some(Astro {
            id: self.gigante_gaseoso,
            centro: CENTRO_DEL_GIGANTE + ajuste,
            radio: RADIO_DEL_GIGANTE,
            paralaje: PARALAJE_DEL_GIGANTE,
            visibilidad: 1.0,
        });
    }

    pub fn poner_gigante_en(&self, escena: &mut Escena, centro: Vec2, radio: f32) {
        escena.astro = Some(Astro {
            id: self.gigante_gaseoso,
            centro,
            radio,
            paralaje: 0.0,
            visibilidad: 1.0,
        });
    }

    pub fn poner_gigante_en_el_horizonte(&self, escena: &mut Escena) {
        let cielo = escena.ambiente.cielo;
        let (centro, visibilidad) = cielo.proyectar(CENTRO_DEL_GIGANTE, escena.camara.campo_visual);
        self.poner_gigante_gaseoso(escena, centro - CENTRO_DEL_GIGANTE);
        if let Some(astro) = &mut escena.astro {
            astro.visibilidad = visibilidad;
        }
    }

    pub fn logo(&self, altura: f32, ancho: f32) -> Option<Ilustracion> {
        let tamanio = Vec2::new(ancho, ancho / ASPECTO_DEL_LOGO);
        let marco = Recuadro {
            ancla: Vec2::ZERO,
            esquina: Vec2::Y * altura - tamanio * 0.5,
            tamanio,
        };
        self.logo.map(|id| Ilustracion::en_recuadro(id, marco))
    }

    pub fn vineta(&self, cual: Vineta) -> Option<Ilustracion> {
        let id = match cual {
            Vineta::Llave => self.vineta_llave,
            Vineta::Gafas => self.vineta_gafas,
            Vineta::OjoAzul => self.vineta_ojo_azul,
        };
        id.map(Ilustracion::a_pantalla_completa)
    }
}

pub fn cargar_si_existe(almacen: &mut Almacen, nombre: &str) -> Option<IdIlustracion> {
    let id = almacen.cargar_ilustracion(nombre);
    almacen.ilustracion_cargada(id).then_some(id)
}
