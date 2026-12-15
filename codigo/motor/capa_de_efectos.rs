use super::cinta::{Cinta, VerticeDeCinta, trazar_cintas};
use super::pluma::{DatosDePluma, Pluma};
use super::tuberias_de_efectos::{crear_tuberia_de_cintas, crear_tuberia_de_plumas};

const PLUMAS_MAXIMAS: usize = 64;
const VERTICES_DE_CINTA_MAXIMOS: usize = 24_576;
const VERTICES_POR_VOLUMEN: u32 = 36;

pub struct CapaDeEfectos {
    plumas: wgpu::RenderPipeline,
    cintas: wgpu::RenderPipeline,
    instancias_de_plumas: wgpu::Buffer,
    vertices_de_cintas: wgpu::Buffer,
}

impl CapaDeEfectos {
    pub fn crear(
        dispositivo: &wgpu::Device,
        formato_y_muestras: (wgpu::TextureFormat, u32),
        disposicion_de_camara: &wgpu::BindGroupLayout,
    ) -> Self {
        let disposiciones = [Some(disposicion_de_camara)];
        Self {
            plumas: crear_tuberia_de_plumas(dispositivo, formato_y_muestras, &disposiciones),
            cintas: crear_tuberia_de_cintas(dispositivo, formato_y_muestras, &disposiciones),
            instancias_de_plumas: crear_bufer(
                dispositivo,
                PLUMAS_MAXIMAS * size_of::<DatosDePluma>(),
            ),
            vertices_de_cintas: crear_bufer(
                dispositivo,
                VERTICES_DE_CINTA_MAXIMOS * size_of::<VerticeDeCinta>(),
            ),
        }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        cintas: &[Cinta],
        plumas: &[Pluma],
    ) {
        let mut vertices = trazar_cintas(cintas);
        vertices.truncate(VERTICES_DE_CINTA_MAXIMOS);
        if !vertices.is_empty() {
            cola.write_buffer(&self.vertices_de_cintas, 0, bytemuck::cast_slice(&vertices));
            pase.set_pipeline(&self.cintas);
            pase.set_vertex_buffer(0, self.vertices_de_cintas.slice(..));
            pase.draw(0..vertices.len() as u32, 0..1);
        }
        let datos: Vec<DatosDePluma> = plumas
            .iter()
            .take(PLUMAS_MAXIMAS)
            .map(DatosDePluma::from)
            .collect();
        if !datos.is_empty() {
            cola.write_buffer(&self.instancias_de_plumas, 0, bytemuck::cast_slice(&datos));
            pase.set_pipeline(&self.plumas);
            pase.set_vertex_buffer(0, self.instancias_de_plumas.slice(..));
            pase.draw(0..VERTICES_POR_VOLUMEN, 0..datos.len() as u32);
        }
    }
}

fn crear_bufer(dispositivo: &wgpu::Device, tamanio: usize) -> wgpu::Buffer {
    dispositivo.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: tamanio as wgpu::BufferAddress,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
