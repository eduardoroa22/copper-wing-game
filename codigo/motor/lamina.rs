use super::textura::{
    crear_vista_de_profundidad, crear_vista_intermedia, crear_vista_multimuestra,
};

pub struct Lamina {
    multimuestra: Option<wgpu::TextureView>,
    profundidad: wgpu::TextureView,
}

pub struct Intermedia {
    lamina: Lamina,
    color: wgpu::TextureView,
    pub grupo: wgpu::BindGroup,
}

pub struct Muestreo {
    pub disposicion: wgpu::BindGroupLayout,
    pub muestreador: wgpu::Sampler,
}

impl Muestreo {
    pub fn enlazar(
        &self,
        dispositivo: &wgpu::Device,
        vista: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.disposicion,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(vista),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.muestreador),
                },
            ],
        })
    }
}

#[derive(Clone, Copy)]
pub struct Medidas {
    pub formato: wgpu::TextureFormat,
    pub muestras: u32,
    pub ancho: u32,
    pub alto: u32,
}

impl Lamina {
    pub fn crear(dispositivo: &wgpu::Device, medidas: Medidas) -> Self {
        let Medidas {
            formato,
            muestras,
            ancho,
            alto,
        } = medidas;
        Self {
            multimuestra: (muestras > 1)
                .then(|| crear_vista_multimuestra(dispositivo, formato, muestras, ancho, alto)),
            profundidad: crear_vista_de_profundidad(dispositivo, muestras, ancho, alto),
        }
    }

    pub fn abrir_pase<'a>(
        &self,
        codificador: &'a mut wgpu::CommandEncoder,
        destino: &wgpu::TextureView,
        carga: wgpu::LoadOp<wgpu::Color>,
    ) -> wgpu::RenderPass<'a> {
        let (vista, resolucion) = match &self.multimuestra {
            Some(multimuestra) => (multimuestra, Some(destino)),
            None => (destino, None),
        };
        codificador.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: vista,
                depth_slice: None,
                resolve_target: resolucion,
                ops: wgpu::Operations {
                    load: carga,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.profundidad,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
}

impl Intermedia {
    pub fn crear(dispositivo: &wgpu::Device, muestreo: &Muestreo, medidas: Medidas) -> Self {
        let color =
            crear_vista_intermedia(dispositivo, medidas.formato, medidas.ancho, medidas.alto);
        let grupo = muestreo.enlazar(dispositivo, &color);
        Self {
            lamina: Lamina::crear(dispositivo, medidas),
            color,
            grupo,
        }
    }

    pub fn abrir_pase<'a>(
        &self,
        codificador: &'a mut wgpu::CommandEncoder,
    ) -> wgpu::RenderPass<'a> {
        self.lamina.abrir_pase(
            codificador,
            &self.color,
            wgpu::LoadOp::Clear(wgpu::Color::BLACK),
        )
    }
}
