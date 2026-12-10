use super::resplandor::{DatosDeResplandor, Resplandor};
use super::tuberias::crear_tuberia_de_resplandor;

const RESPLANDORES_MAXIMOS: usize = 2048;
const VERTICES_POR_CUADRO: u32 = 6;

pub struct CapaDeResplandor {
    tuberia: wgpu::RenderPipeline,
    instancias: wgpu::Buffer,
}

impl CapaDeResplandor {
    pub fn crear(
        dispositivo: &wgpu::Device,
        formato: wgpu::TextureFormat,
        muestras: u32,
        disposicion_de_camara: &wgpu::BindGroupLayout,
    ) -> Self {
        let instancias = dispositivo.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (RESPLANDORES_MAXIMOS * size_of::<DatosDeResplandor>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            tuberia: crear_tuberia_de_resplandor(
                dispositivo,
                formato,
                muestras,
                &[Some(disposicion_de_camara)],
            ),
            instancias,
        }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        resplandores: &[Resplandor],
    ) {
        let datos: Vec<DatosDeResplandor> = resplandores
            .iter()
            .take(RESPLANDORES_MAXIMOS)
            .map(DatosDeResplandor::from)
            .collect();
        if datos.is_empty() {
            return;
        }
        cola.write_buffer(&self.instancias, 0, bytemuck::cast_slice(&datos));
        pase.set_pipeline(&self.tuberia);
        pase.set_vertex_buffer(0, self.instancias.slice(..));
        pase.draw(0..VERTICES_POR_CUADRO, 0..datos.len() as u32);
    }
}
