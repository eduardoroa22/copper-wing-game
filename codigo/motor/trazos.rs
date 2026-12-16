use super::capa_de_agua::CapaDeAgua;
use super::capa_de_animados::CapaDeAnimados;
use super::capa_de_brillo::CapaDeBrillo;
use super::capa_de_efectos::CapaDeEfectos;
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
    pub agua: CapaDeAgua,
    pub animados: CapaDeAnimados,
    pub resplandor: CapaDeResplandor,
    pub efectos: CapaDeEfectos,
    pub ilustraciones: CapaDeIlustraciones,
    pub interfaz: CapaDeInterfaz,
    pub texto: CapaDeTexto,
    pub reescalado: CapaDeReescalado,
    pub brillo: CapaDeBrillo,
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
                (formato, muestras),
                false,
                &[Some(camara), Some(textura)],
            ),
            agua: CapaDeAgua::crear(dispositivo, (formato, muestras), camara, textura),
            animados: CapaDeAnimados::crear(dispositivo, (formato, muestras), camara, textura),
            resplandor: CapaDeResplandor::crear(dispositivo, formato, muestras, camara),
            efectos: CapaDeEfectos::crear(dispositivo, (formato, muestras), camara),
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
            brillo: CapaDeBrillo::crear(lienzo),
        }
    }
}
