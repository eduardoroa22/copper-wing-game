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
