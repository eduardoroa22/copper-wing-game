use super::malla::{disposicion_de_instancias, disposicion_de_vertices};
use super::resplandor::disposicion_de_resplandores;
use super::textura::FORMATO_DE_PROFUNDIDAD;

const SOMBREADOR_DE_MODELOS: &str = concat!(
    include_str!("../../sombreadores/modelo.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);
const SOMBREADOR_DE_CIELO: &str = concat!(
    include_str!("../../sombreadores/cielo.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);
const SOMBREADOR_DE_INTERFAZ: &str = concat!(
    include_str!("../../sombreadores/interfaz.wgsl"),
    include_str!("../../sombreadores/interfaz_formas.wgsl"),
    include_str!("../../sombreadores/interfaz_iconos.wgsl"),
    include_str!("../../sombreadores/interfaz_tablero.wgsl"),
    include_str!("../../sombreadores/interfaz_marcadores.wgsl"),
    include_str!("../../sombreadores/interfaz_radio.wgsl"),
    include_str!("../../sombreadores/interfaz_mira.wgsl"),
    include_str!("../../sombreadores/interfaz_efectos.wgsl"),
    include_str!("../../sombreadores/interfaz_secuestro.wgsl"),
);
const SOMBREADOR_DE_TEXTO: &str = include_str!("../../sombreadores/texto.wgsl");
const SOMBREADOR_DE_RESPLANDOR: &str = include_str!("../../sombreadores/resplandor.wgsl");
const SOMBREADOR_DE_REESCALADO: &str = include_str!("../../sombreadores/reescalado.wgsl");
const SOMBREADOR_DE_ILUSTRACIONES: &str = concat!(
    include_str!("../../sombreadores/ilustracion_comun.wgsl"),
    include_str!("../../sombreadores/ilustracion.wgsl"),
);
const SOMBREADOR_DEL_ASTRO: &str = concat!(
    include_str!("../../sombreadores/astro.wgsl"),
    include_str!("../../sombreadores/ilustracion_comun.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);

pub fn crear_disposicion_de_uniforme(dispositivo: &wgpu::Device) -> wgpu::BindGroupLayout {
    dispositivo.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

pub fn crear_disposicion_de_textura(dispositivo: &wgpu::Device) -> wgpu::BindGroupLayout {
    dispositivo.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

pub fn crear_tuberia_de_modelos(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    muestras: u32,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let bufers = [
        Some(disposicion_de_vertices()),
        Some(disposicion_de_instancias()),
    ];
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_MODELOS,
        formato,
        disposiciones,
        bufers: &bufers,
        caras_ocultas: Some(wgpu::Face::Back),
        escribe_profundidad: true,
        comparacion: wgpu::CompareFunction::Less,
        mezcla: None,
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_resplandor(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    muestras: u32,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_RESPLANDOR,
        formato,
        disposiciones,
        bufers: &[Some(disposicion_de_resplandores())],
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Less,
        mezcla: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_cielo(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    muestras: u32,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_CIELO,
        formato,
        disposiciones,
        bufers: &[],
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Always,
        mezcla: None,
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_interfaz(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    muestras: u32,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_INTERFAZ,
        formato,
        disposiciones,
        bufers: &[],
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Always,
        mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_texto(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    muestras: u32,
    bufers: &[Option<wgpu::VertexBufferLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_TEXTO,
        formato,
        disposiciones: &[],
        bufers,
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Always,
        mezcla: Some(wgpu::BlendState::ALPHA_BLENDING),
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_reescalado(
    dispositivo: &wgpu::Device,
    formato: wgpu::TextureFormat,
    muestras: u32,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: SOMBREADOR_DE_REESCALADO,
        formato,
        disposiciones,
        bufers: &[],
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Always,
        mezcla: None,
    };
    plano.construir(dispositivo)
}

pub fn crear_tuberia_de_ilustraciones(
    dispositivo: &wgpu::Device,
    (formato, muestras): (wgpu::TextureFormat, u32),
    del_astro: bool,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
    bufers: &[Option<wgpu::VertexBufferLayout>],
) -> wgpu::RenderPipeline {
    let plano = Plano {
        muestras,
        codigo: if del_astro {
            SOMBREADOR_DEL_ASTRO
        } else {
            SOMBREADOR_DE_ILUSTRACIONES
        },
        formato,
        disposiciones,
        bufers,
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Always,
        mezcla: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
    };
    plano.construir(dispositivo)
}

struct Plano<'a> {
    muestras: u32,
    codigo: &'a str,
    formato: wgpu::TextureFormat,
    disposiciones: &'a [Option<&'a wgpu::BindGroupLayout>],
    bufers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    caras_ocultas: Option<wgpu::Face>,
    escribe_profundidad: bool,
    comparacion: wgpu::CompareFunction,
    mezcla: Option<wgpu::BlendState>,
}

impl Plano<'_> {
    fn construir(&self, dispositivo: &wgpu::Device) -> wgpu::RenderPipeline {
        let modulo = dispositivo.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(self.codigo.into()),
        });
        let distribucion = dispositivo.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: self.disposiciones,
            immediate_size: 0,
        });
        dispositivo.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&distribucion),
            vertex: wgpu::VertexState {
                module: &modulo,
                entry_point: Some("vertice"),
                compilation_options: Default::default(),
                buffers: self.bufers,
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: self.caras_ocultas,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: FORMATO_DE_PROFUNDIDAD,
                depth_write_enabled: Some(self.escribe_profundidad),
                depth_compare: Some(self.comparacion),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: self.muestras,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &modulo,
                entry_point: Some("fragmento"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.formato,
                    blend: self.mezcla,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}

#[cfg(test)]
#[path = "pruebas_de_sombreadores.rs"]
mod pruebas;
