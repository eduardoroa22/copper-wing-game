use super::textura::FORMATO_DE_PROFUNDIDAD;

pub struct Plano<'a> {
    pub muestras: u32,
    pub codigo: &'a str,
    pub entrada: &'a str,
    pub fragmento: &'a str,
    pub formato: wgpu::TextureFormat,
    pub disposiciones: &'a [Option<&'a wgpu::BindGroupLayout>],
    pub bufers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub caras_ocultas: Option<wgpu::Face>,
    pub escribe_profundidad: bool,
    pub comparacion: wgpu::CompareFunction,
    pub mezcla: Option<wgpu::BlendState>,
}

impl Plano<'_> {
    pub fn construir(&self, dispositivo: &wgpu::Device) -> wgpu::RenderPipeline {
        let profundidad = wgpu::DepthStencilState {
            format: FORMATO_DE_PROFUNDIDAD,
            depth_write_enabled: Some(self.escribe_profundidad),
            depth_compare: Some(self.comparacion),
            stencil: Default::default(),
            bias: Default::default(),
        };
        self.armar(dispositivo, Some(profundidad))
    }

    pub fn construir_sin_profundidad(&self, dispositivo: &wgpu::Device) -> wgpu::RenderPipeline {
        self.armar(dispositivo, None)
    }

    fn armar(
        &self,
        dispositivo: &wgpu::Device,
        profundidad: Option<wgpu::DepthStencilState>,
    ) -> wgpu::RenderPipeline {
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
                entry_point: Some(self.entrada),
                compilation_options: Default::default(),
                buffers: self.bufers,
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: self.caras_ocultas,
                ..Default::default()
            },
            depth_stencil: profundidad,
            multisample: wgpu::MultisampleState {
                count: self.muestras,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &modulo,
                entry_point: Some(self.fragmento),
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
