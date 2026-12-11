use super::capa_de_ilustraciones::{CapaDeIlustraciones, Disposiciones};
use super::capa_de_interfaz::CapaDeInterfaz;
use super::capa_de_reescalado::CapaDeReescalado;
use super::capa_de_resplandor::CapaDeResplandor;
use super::capa_de_texto::CapaDeTexto;
use super::lienzo::Lienzo;
use super::tuberias;

pub struct Trazos {
    pub cielo: wgpu::RenderPipeline,
    pub modelos: wgpu::RenderPipeline,
    pub resplandor: CapaDeResplandor,
    pub ilustraciones: CapaDeIlustraciones,
    pub interfaz: CapaDeInterfaz,
    pub texto: CapaDeTexto,
    pub reescalado: CapaDeReescalado,
}

impl Trazos {
    pub fn crear(
        lienzo: &Lienzo,
        camara: &wgpu::BindGroupLayout,
        textura: &wgpu::BindGroupLayout,
        ilustracion: &wgpu::BindGroupLayout,
    ) -> Self {
        let dispositivo = &lienzo.dispositivo;
        let (formato, muestras) = (lienzo.formato(), lienzo.muestras());
        Self {
            cielo: tuberias::crear_tuberia_de_cielo(
                dispositivo,
                formato,
                muestras,
                &[Some(camara)],
            ),
            modelos: tuberias::crear_tuberia_de_modelos(
                dispositivo,
                formato,
                muestras,
                &[Some(camara), Some(textura)],
            ),
            resplandor: CapaDeResplandor::crear(dispositivo, formato, muestras, camara),
            ilustraciones: CapaDeIlustraciones::crear(
                dispositivo,
                (formato, muestras),
                Disposiciones {
                    camara,
                    textura: ilustracion,
                },
            ),
            interfaz: CapaDeInterfaz::crear(dispositivo, formato, muestras),
            texto: CapaDeTexto::crear(dispositivo, formato, muestras),
            reescalado: CapaDeReescalado::crear(lienzo),
        }
    }
}
