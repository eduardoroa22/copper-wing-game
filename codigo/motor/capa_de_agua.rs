use super::malla::{disposicion_de_instancias, disposicion_de_vertices};
use super::modelo_gpu::ModeloGpu;
use super::plano::Plano;
use super::tuberias::{ENTRADA_COMUN, FRAGMENTO_COMUN, SOMBREADOR_DE_MODELOS};

pub const SOMBREADOR_DEL_AGUA: &str = concat!(
    include_str!("../../sombreadores/agua.wgsl"),
    include_str!("../../sombreadores/niebla_comun.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);
const VERTICES_DEL_PLANO: u32 = 6;
const MEZCLA_DEL_AGUA: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
};

pub struct CapaDeAgua {
    reflejos: wgpu::RenderPipeline,
    superficie: wgpu::RenderPipeline,
}

impl CapaDeAgua {
    pub fn crear(
        dispositivo: &wgpu::Device,
        (formato, muestras): (wgpu::TextureFormat, u32),
        camara: &wgpu::BindGroupLayout,
        textura: &wgpu::BindGroupLayout,
    ) -> Self {
        let reflejos = Plano {
            muestras,
            codigo: SOMBREADOR_DE_MODELOS,
            entrada: "vertice_reflejado",
            fragmento: "fragmento_reflejado",
            formato,
            disposiciones: &[Some(camara), Some(textura)],
            bufers: &[
                Some(disposicion_de_vertices()),
                Some(disposicion_de_instancias()),
            ],
            caras_ocultas: Some(wgpu::Face::Front),
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::Less,
            mezcla: None,
        };
        let superficie = Plano {
            muestras,
            codigo: SOMBREADOR_DEL_AGUA,
            entrada: ENTRADA_COMUN,
            fragmento: FRAGMENTO_COMUN,
            formato,
            disposiciones: &[Some(camara)],
            bufers: &[],
            caras_ocultas: None,
            escribe_profundidad: true,
            comparacion: wgpu::CompareFunction::Less,
            mezcla: Some(MEZCLA_DEL_AGUA),
        };
        Self {
            reflejos: reflejos.construir(dispositivo),
            superficie: superficie.construir(dispositivo),
        }
    }

    pub fn dibujar(&self, pase: &mut wgpu::RenderPass, reflejados: &[(&ModeloGpu, u32)]) {
        pase.set_pipeline(&self.reflejos);
        for (modelo, cantidad) in reflejados {
            modelo.repetir(pase, *cantidad);
        }
        pase.set_pipeline(&self.superficie);
        pase.draw(0..VERTICES_DEL_PLANO, 0..1);
    }
}
