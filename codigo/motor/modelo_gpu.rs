use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::esqueleto::Esqueleto;
use super::lienzo::Lienzo;
use super::malla::Instancia;
use super::modelo::{DatosModelo, DatosPieza};
use super::textura::crear_vista_de_color;
use crate::utilidades::ImagenColor;

const INSTANCIAS_MAXIMAS: usize = 512;

struct PiezaGpu {
    vertices: wgpu::Buffer,
    ataduras: Option<wgpu::Buffer>,
    indices: wgpu::Buffer,
    cantidad_de_indices: u32,
    grupo_de_textura: wgpu::BindGroup,
}

pub struct ModeloGpu {
    piezas: Vec<PiezaGpu>,
    instancias: wgpu::Buffer,
    esqueleto: Option<Esqueleto>,
}

pub struct MaterialCompartido<'a> {
    pub disposicion: &'a wgpu::BindGroupLayout,
    pub muestreador: &'a wgpu::Sampler,
}

impl MaterialCompartido<'_> {
    pub fn vestir(&self, lienzo: &Lienzo, imagen: &ImagenColor) -> wgpu::BindGroup {
        let dispositivo = &lienzo.dispositivo;
        let vista = crear_vista_de_color(dispositivo, &lienzo.cola, imagen);
        dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: self.disposicion,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&vista),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(self.muestreador),
                },
            ],
        })
    }
}

impl ModeloGpu {
    pub fn crear(lienzo: &Lienzo, material: &MaterialCompartido, datos: &DatosModelo) -> Self {
        Self::vestido(lienzo, datos, |imagen| material.vestir(lienzo, imagen))
    }

    pub fn vestido(
        lienzo: &Lienzo,
        datos: &DatosModelo,
        vestir: impl Fn(&ImagenColor) -> wgpu::BindGroup,
    ) -> Self {
        let piezas = datos
            .piezas
            .iter()
            .map(|pieza| PiezaGpu::crear(lienzo, vestir(&pieza.imagen), pieza))
            .collect();
        let instancias = lienzo.dispositivo.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (INSTANCIAS_MAXIMAS * size_of::<Instancia>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            piezas,
            instancias,
            esqueleto: datos.esqueleto.clone(),
        }
    }

    pub fn esqueleto(&self) -> Option<&Esqueleto> {
        self.esqueleto.as_ref()
    }

    pub fn dibujar_animado(&self, pase: &mut wgpu::RenderPass) {
        for pieza in &self.piezas {
            if let Some(ataduras) = &pieza.ataduras {
                pase.set_vertex_buffer(2, ataduras.slice(..));
                pieza.dibujar(pase, 1);
            }
        }
    }

    pub fn repetir(&self, pase: &mut wgpu::RenderPass, cantidad: u32) {
        pase.set_vertex_buffer(1, self.instancias.slice(..));
        for pieza in &self.piezas {
            pieza.dibujar(pase, cantidad);
        }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        instancias: &[Instancia],
    ) -> u32 {
        let visibles = &instancias[..instancias.len().min(INSTANCIAS_MAXIMAS)];
        if visibles.is_empty() {
            return 0;
        }
        cola.write_buffer(&self.instancias, 0, bytemuck::cast_slice(visibles));
        self.repetir(pase, visibles.len() as u32);
        visibles.len() as u32
    }
}

impl PiezaGpu {
    fn dibujar(&self, pase: &mut wgpu::RenderPass, cantidad: u32) {
        pase.set_bind_group(1, &self.grupo_de_textura, &[]);
        pase.set_vertex_buffer(0, self.vertices.slice(..));
        pase.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pase.draw_indexed(0..self.cantidad_de_indices, 0, 0..cantidad);
    }

    fn crear(lienzo: &Lienzo, grupo_de_textura: wgpu::BindGroup, datos: &DatosPieza) -> Self {
        let dispositivo = &lienzo.dispositivo;
        let vertices = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&datos.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let ataduras = (!datos.ataduras.is_empty()).then(|| {
            dispositivo.create_buffer_init(&BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&datos.ataduras),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        let indices = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&datos.indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertices,
            ataduras,
            indices,
            cantidad_de_indices: datos.indices.len() as u32,
            grupo_de_textura,
        }
    }
}
