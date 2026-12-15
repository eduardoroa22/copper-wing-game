use super::lamina::Muestreo;
use super::textura::crear_vista_intermedia;

pub const NIVELES: usize = 3;
const REDUCCIONES: [u32; NIVELES] = [4, 8, 16];

pub struct Cara {
    vista: wgpu::TextureView,
    pub grupo: wgpu::BindGroup,
}

pub struct Nivel {
    pub ida: Cara,
    pub vuelta: Cara,
}

pub struct LaminasDeBrillo {
    pub niveles: [Nivel; NIVELES],
}

impl LaminasDeBrillo {
    pub fn crear(
        dispositivo: &wgpu::Device,
        muestreo: &Muestreo,
        formato: wgpu::TextureFormat,
        (ancho, alto): (u32, u32),
    ) -> Self {
        let cara = |reduccion: u32| {
            let vista =
                crear_vista_intermedia(dispositivo, formato, ancho / reduccion, alto / reduccion);
            let grupo = muestreo.enlazar(dispositivo, &vista);
            Cara { vista, grupo }
        };
        Self {
            niveles: REDUCCIONES.map(|reduccion| Nivel {
                ida: cara(reduccion),
                vuelta: cara(reduccion),
            }),
        }
    }
}

impl Cara {
    pub fn pintar(
        &self,
        codificador: &mut wgpu::CommandEncoder,
        tuberia: &wgpu::RenderPipeline,
        origen: &wgpu::BindGroup,
    ) {
        let mut pase = codificador.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.vista,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pase.set_pipeline(tuberia);
        pase.set_bind_group(0, origen, &[]);
        pase.draw(0..3, 0..1);
    }
}
