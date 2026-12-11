use bytemuck::{Pod, Zeroable};
use glam::Mat4;

use super::resalte::Resalte;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertice {
    pub posicion: [f32; 3],
    pub normal: [f32; 3],
    pub coordenada: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instancia {
    matriz: [[f32; 4]; 4],
    resalte: Resalte,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Atadura {
    pub huesos: [u8; 4],
    pub pesos: [u16; 4],
}

impl Atadura {
    pub fn nueva(huesos: [u16; 4], pesos: [f32; 4]) -> Self {
        Self {
            huesos: huesos.map(|hueso| hueso.min(u16::from(u8::MAX)) as u8),
            pesos: pesos.map(|peso| (peso.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16),
        }
    }
}

impl Instancia {
    pub fn nueva(transformacion: Mat4, resalte: Resalte) -> Self {
        Self {
            matriz: transformacion.to_cols_array_2d(),
            resalte,
        }
    }
}

const ATRIBUTOS_DE_VERTICE: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];

const ATRIBUTOS_DE_INSTANCIA: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    3 => Float32x4,
    4 => Float32x4,
    5 => Float32x4,
    6 => Float32x4,
    7 => Float32x4,
    8 => Float32x4
];

const ATRIBUTOS_DE_ATADURA: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![9 => Uint8x4, 10 => Unorm16x4];

pub fn disposicion_de_ataduras() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<Atadura>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATRIBUTOS_DE_ATADURA,
    }
}

pub fn disposicion_de_vertices() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertice>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATRIBUTOS_DE_VERTICE,
    }
}

pub fn disposicion_de_instancias() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<Instancia>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATRIBUTOS_DE_INSTANCIA,
    }
}
