use wgpu::util::{DeviceExt, TextureDataOrder};

use crate::utilidades::{ImagenColor, cadena_de_reducciones};

pub const FORMATO_DE_PROFUNDIDAD: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub const MUESTRAS_POR_PIXEL: u32 = 4;

pub fn crear_vista_de_color(
    dispositivo: &wgpu::Device,
    cola: &wgpu::Queue,
    imagen: &ImagenColor,
) -> wgpu::TextureView {
    let niveles = cadena_de_reducciones(imagen.clone());
    let datos: Vec<u8> = niveles
        .iter()
        .flat_map(|nivel| nivel.pixeles.iter().copied())
        .collect();
    let descriptor = wgpu::TextureDescriptor {
        label: None,
        size: extension(imagen.ancho, imagen.alto),
        mip_level_count: niveles.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    dispositivo
        .create_texture_with_data(cola, &descriptor, TextureDataOrder::MipMajor, &datos)
        .create_view(&wgpu::TextureViewDescriptor::default())
}

pub fn crear_vista_de_profundidad(
    dispositivo: &wgpu::Device,
    ancho: u32,
    alto: u32,
) -> wgpu::TextureView {
    let descriptor = wgpu::TextureDescriptor {
        label: None,
        size: extension(ancho, alto),
        mip_level_count: 1,
        sample_count: MUESTRAS_POR_PIXEL,
        dimension: wgpu::TextureDimension::D2,
        format: FORMATO_DE_PROFUNDIDAD,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    dispositivo
        .create_texture(&descriptor)
        .create_view(&wgpu::TextureViewDescriptor::default())
}

pub fn crear_vista_multimuestra(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    ancho: u32,
    alto: u32,
) -> wgpu::TextureView {
    let descriptor = wgpu::TextureDescriptor {
        label: None,
        size: extension(ancho, alto),
        mip_level_count: 1,
        sample_count: MUESTRAS_POR_PIXEL,
        dimension: wgpu::TextureDimension::D2,
        format: formato,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    };
    dispositivo
        .create_texture(&descriptor)
        .create_view(&wgpu::TextureViewDescriptor::default())
}

pub fn crear_muestreador(dispositivo: &wgpu::Device) -> wgpu::Sampler {
    dispositivo.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

fn extension(ancho: u32, alto: u32) -> wgpu::Extent3d {
    wgpu::Extent3d {
        width: ancho.max(1),
        height: alto.max(1),
        depth_or_array_layers: 1,
    }
}
