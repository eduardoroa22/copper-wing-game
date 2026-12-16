use super::cinta::disposicion_de_cintas;
use super::plano::Plano;
use super::pluma::disposicion_de_plumas;
use super::tuberias::{ENTRADA_COMUN, FRAGMENTO_COMUN};

pub(super) const SOMBREADOR_DE_PLUMAS: &str = include_str!("../../sombreadores/pluma.wgsl");
pub(super) const SOMBREADOR_DE_CINTAS: &str = include_str!("../../sombreadores/cinta.wgsl");

pub fn crear_tuberia_de_plumas(
    dispositivo: &wgpu::Device,
    (formato, muestras): (wgpu::TextureFormat, u32),
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_PLUMAS,
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers: &[Some(disposicion_de_plumas())],
        fragmento: FRAGMENTO_COMUN,
        caras_ocultas: Some(wgpu::Face::Front),
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Less,
        mezcla: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_cintas(
    dispositivo: &wgpu::Device,
    (formato, muestras): (wgpu::TextureFormat, u32),
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_CINTAS,
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers: &[Some(disposicion_de_cintas())],
        fragmento: FRAGMENTO_COMUN,
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Less,
        mezcla: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
    };
    plano.construir(dispositivo)
}
