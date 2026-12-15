use super::malla::{disposicion_de_ataduras, disposicion_de_instancias, disposicion_de_vertices};
use super::plano::Plano;
use super::resplandor::disposicion_de_resplandores;

pub const SOMBREADOR_DE_MODELOS: &str = concat!(
    include_str!("../../sombreadores/modelo.wgsl"),
    include_str!("../../sombreadores/modelo_reflejado.wgsl"),
    include_str!("../../sombreadores/niebla_comun.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);
const SOMBREADOR_DE_ANIMADOS: &str = concat!(
    include_str!("../../sombreadores/modelo.wgsl"),
    include_str!("../../sombreadores/modelo_animado.wgsl"),
    include_str!("../../sombreadores/niebla_comun.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);
pub const ENTRADA_COMUN: &str = "vertice";
pub const FRAGMENTO_COMUN: &str = "fragmento";
const ENTRADA_DE_ANIMADOS: &str = "vertice_animado";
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
    include_str!("../../sombreadores/interfaz_radar.wgsl"),
);
const SOMBREADOR_DE_TEXTO: &str = include_str!("../../sombreadores/texto.wgsl");
const SOMBREADOR_DE_RESPLANDOR: &str = include_str!("../../sombreadores/resplandor.wgsl");
pub const SOMBREADOR_DE_REESCALADO: &str = include_str!("../../sombreadores/reescalado.wgsl");
const SOMBREADOR_DE_ILUSTRACIONES: &str = concat!(
    include_str!("../../sombreadores/ilustracion_comun.wgsl"),
    include_str!("../../sombreadores/ilustracion.wgsl"),
);
const SOMBREADOR_DEL_ASTRO: &str = concat!(
    include_str!("../../sombreadores/astro.wgsl"),
    include_str!("../../sombreadores/ilustracion_comun.wgsl"),
    include_str!("../../sombreadores/cielo_comun.wgsl"),
);

const MEZCLA_SIN_BRILLO: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent::OVER,
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
};

pub fn crear_disposicion_de_uniforme(
    dispositivo: &wgpu::Device,
    desplazable: bool,
) -> wgpu::BindGroupLayout {
    dispositivo.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: desplazable,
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
    (formato, muestras): (wgpu::TextureFormat, u32),
    animados: bool,
    disposiciones: &[Option<&wgpu::BindGroupLayout>],
) -> wgpu::RenderPipeline {
    let mut bufers = vec![
        Some(disposicion_de_vertices()),
        Some(disposicion_de_instancias()),
    ];
    let (codigo, entrada) = if animados {
        bufers.push(Some(disposicion_de_ataduras()));
        (SOMBREADOR_DE_ANIMADOS, ENTRADA_DE_ANIMADOS)
    } else {
        (SOMBREADOR_DE_MODELOS, ENTRADA_COMUN)
    };
    let plano = Plano {
        muestras,
        codigo,
        entrada,
        formato,
        disposiciones,
        bufers: &bufers,
        fragmento: FRAGMENTO_COMUN,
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
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers: &[Some(disposicion_de_resplandores())],
        fragmento: FRAGMENTO_COMUN,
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
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers: &[],
        fragmento: FRAGMENTO_COMUN,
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
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers: &[],
        fragmento: FRAGMENTO_COMUN,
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
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones: &[],
        bufers,
        fragmento: FRAGMENTO_COMUN,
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
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers: &[],
        fragmento: FRAGMENTO_COMUN,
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
        entrada: ENTRADA_COMUN,
        formato,
        disposiciones,
        bufers,
        fragmento: FRAGMENTO_COMUN,
        caras_ocultas: None,
        escribe_profundidad: false,
        comparacion: wgpu::CompareFunction::Always,
        mezcla: Some(MEZCLA_SIN_BRILLO),
    };
    plano.construir(dispositivo)
}

#[cfg(test)]
#[path = "pruebas_de_sombreadores.rs"]
mod pruebas;
