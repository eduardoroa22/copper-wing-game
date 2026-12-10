use super::texto::{Texto, VerticeDeTexto, trazar_textos};
use super::tuberias;

const VERTICES_MAXIMOS: usize = 120_000;

const ATRIBUTOS: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];

pub struct CapaDeTexto {
    tuberia: wgpu::RenderPipeline,
    bufer: wgpu::Buffer,
}

impl CapaDeTexto {
    pub fn crear(dispositivo: &wgpu::Device, formato: wgpu::TextureFormat, muestras: u32) -> Self {
        let disposicion = wgpu::VertexBufferLayout {
            array_stride: size_of::<VerticeDeTexto>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATRIBUTOS,
        };
        let bufer = dispositivo.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (VERTICES_MAXIMOS * size_of::<VerticeDeTexto>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            tuberia: tuberias::crear_tuberia_de_texto(
                dispositivo,
                formato,
                muestras,
                &[Some(disposicion)],
            ),
            bufer,
        }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        textos: &[Texto],
        aspecto: f32,
    ) {
        let vertices = trazar_textos(textos, aspecto);
        let visibles = &vertices[..vertices.len().min(VERTICES_MAXIMOS)];
        if visibles.is_empty() {
            return;
        }
        cola.write_buffer(&self.bufer, 0, bytemuck::cast_slice(visibles));
        pase.set_pipeline(&self.tuberia);
        pase.set_vertex_buffer(0, self.bufer.slice(..));
        pase.draw(0..visibles.len() as u32, 0..1);
    }
}
