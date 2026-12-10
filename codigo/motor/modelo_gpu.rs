use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::lienzo::Lienzo;
use super::malla::MatrizDeInstancia;
use super::modelo::{DatosModelo, DatosPieza};
use super::textura::crear_vista_de_color;

const INSTANCIAS_MAXIMAS: usize = 512;

struct PiezaGpu {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    cantidad_de_indices: u32,
    grupo_de_textura: wgpu::BindGroup,
}

pub struct ModeloGpu {
    piezas: Vec<PiezaGpu>,
    instancias: wgpu::Buffer,
}

pub struct MaterialCompartido<'a> {
    pub disposicion: &'a wgpu::BindGroupLayout,
    pub muestreador: &'a wgpu::Sampler,
}

impl ModeloGpu {
    pub fn crear(lienzo: &Lienzo, material: &MaterialCompartido, datos: &DatosModelo) -> Self {
        let piezas = datos
            .piezas
            .iter()
            .map(|pieza| PiezaGpu::crear(lienzo, material, pieza))
            .collect();
        let instancias = lienzo.dispositivo.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (INSTANCIAS_MAXIMAS * size_of::<MatrizDeInstancia>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { piezas, instancias }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        transformaciones: &[MatrizDeInstancia],
    ) {
        let visibles = &transformaciones[..transformaciones.len().min(INSTANCIAS_MAXIMAS)];
        if visibles.is_empty() {
            return;
        }
        cola.write_buffer(&self.instancias, 0, bytemuck::cast_slice(visibles));
        pase.set_vertex_buffer(1, self.instancias.slice(..));
        for pieza in &self.piezas {
            pase.set_bind_group(1, &pieza.grupo_de_textura, &[]);
            pase.set_vertex_buffer(0, pieza.vertices.slice(..));
            pase.set_index_buffer(pieza.indices.slice(..), wgpu::IndexFormat::Uint32);
            pase.draw_indexed(0..pieza.cantidad_de_indices, 0, 0..visibles.len() as u32);
        }
    }
}

impl PiezaGpu {
    fn crear(lienzo: &Lienzo, material: &MaterialCompartido, datos: &DatosPieza) -> Self {
        let dispositivo = &lienzo.dispositivo;
        let vertices = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&datos.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let indices = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&datos.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let vista = crear_vista_de_color(dispositivo, &lienzo.cola, &datos.imagen);
        let grupo_de_textura = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: material.disposicion,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&vista),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(material.muestreador),
                },
            ],
        });
        Self {
            vertices,
            indices,
            cantidad_de_indices: datos.indices.len() as u32,
            grupo_de_textura,
        }
    }
}
