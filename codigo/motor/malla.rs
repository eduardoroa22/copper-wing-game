use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertice {
    pub posicion: [f32; 3],
    pub normal: [f32; 3],
    pub coordenada: [f32; 2],
}

pub type MatrizDeInstancia = [[f32; 4]; 4];

const ATRIBUTOS_DE_VERTICE: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];

const ATRIBUTOS_DE_INSTANCIA: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4];

pub fn disposicion_de_vertices() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<Vertice>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATRIBUTOS_DE_VERTICE,
    }
}

pub fn disposicion_de_instancias() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<MatrizDeInstancia>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATRIBUTOS_DE_INSTANCIA,
    }
}
