use glam::Vec3;
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::Ambiente;
use super::datos_de_camara::DatosDeCamara;
use super::escena::Retrato;
use super::lienzo::{Cuadro, Lienzo};
use super::malla::Instancia;
use super::modelo_gpu::ModeloGpu;
use super::resalte::Resalte;

const DIRECCION_DE_LA_LUZ: Vec3 = Vec3::new(0.4, 0.6, 0.9);
const DISTANCIA_SIN_NIEBLA: f32 = 1000.0;

pub struct CapaDeRetrato {
    bufer: wgpu::Buffer,
    grupo: wgpu::BindGroup,
}

pub struct Pincel<'a> {
    pub tuberia: &'a wgpu::RenderPipeline,
    pub modelo: &'a ModeloGpu,
}

impl CapaDeRetrato {
    pub fn crear(dispositivo: &wgpu::Device, disposicion: &wgpu::BindGroupLayout) -> Self {
        let bufer = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&<DatosDeCamara as bytemuck::Zeroable>::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let grupo = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: disposicion,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bufer.as_entire_binding(),
            }],
        });
        Self { bufer, grupo }
    }

    pub fn pintar(
        &self,
        codificador: &mut wgpu::CommandEncoder,
        lienzo: &Lienzo,
        cuadro: &Cuadro,
        retrato: &Retrato,
        pincel: Pincel,
    ) {
        let (ancho, alto) = lienzo.tamanio();
        let [izquierda, arriba, ancho_relativo, alto_relativo] = retrato.marco;
        let ventana = [
            izquierda * ancho,
            arriba * alto,
            ancho_relativo * ancho,
            alto_relativo * alto,
        ];
        if ventana[2] < 1.0 || ventana[3] < 1.0 {
            return;
        }
        let ambiente = Ambiente {
            direccion_de_luz: DIRECCION_DE_LA_LUZ,
            color_de_niebla: Vec3::ZERO,
            distancia_de_niebla: DISTANCIA_SIN_NIEBLA,
        };
        let datos = DatosDeCamara::desde(&retrato.camara, &ambiente, ventana[2], ventana[3]);
        lienzo
            .cola
            .write_buffer(&self.bufer, 0, bytemuck::bytes_of(&datos));
        let mut pase = codificador.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: lienzo.multimuestra(),
                depth_slice: None,
                resolve_target: Some(&cuadro.color),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: lienzo.profundidad(),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pase.set_viewport(ventana[0], ventana[1], ventana[2], ventana[3], 0.0, 1.0);
        pase.set_scissor_rect(
            ventana[0] as u32,
            ventana[1] as u32,
            ventana[2] as u32,
            ventana[3] as u32,
        );
        pase.set_bind_group(0, &self.grupo, &[]);
        pase.set_pipeline(pincel.tuberia);
        let instancia = [Instancia::nueva(retrato.transformacion, Resalte::NEUTRO)];
        pincel.modelo.dibujar(&lienzo.cola, &mut pase, &instancia);
    }
}
