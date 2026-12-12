use glam::Vec3;
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::Ambiente;
use super::capa_de_animados::CapaDeAnimados;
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
    pub animados: &'a CapaDeAnimados,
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
        let ventana = retrato.marco.en_pixeles(ancho, alto).map(f32::round);
        if ventana[2] < 1.0 || ventana[3] < 1.0 {
            return;
        }
        let ambiente = Ambiente {
            direccion_de_luz: DIRECCION_DE_LA_LUZ,
            color_de_niebla: Vec3::ZERO,
            distancia_de_niebla: DISTANCIA_SIN_NIEBLA,
            ..Ambiente::default()
        };
        let datos = DatosDeCamara::desde(&retrato.camara, &ambiente, ventana[2], ventana[3]);
        lienzo
            .cola
            .write_buffer(&self.bufer, 0, bytemuck::bytes_of(&datos));
        let mut pase = lienzo.abrir_pase_final(codificador, cuadro, wgpu::LoadOp::Load);
        pase.set_viewport(ventana[0], ventana[1], ventana[2], ventana[3], 0.0, 1.0);
        pase.set_scissor_rect(
            ventana[0] as u32,
            ventana[1] as u32,
            ventana[2] as u32,
            ventana[3] as u32,
        );
        pase.set_bind_group(0, &self.grupo, &[]);
        let instancia = Instancia::nueva(retrato.transformacion, Resalte::NEUTRO);
        match &retrato.actuacion {
            Some(actuacion) if pincel.modelo.esqueleto().is_some() => {
                let figura = (pincel.modelo, actuacion, &instancia);
                pincel
                    .animados
                    .dibujar_retrato(&lienzo.cola, &mut pase, figura);
            }
            _ => {
                pase.set_pipeline(pincel.tuberia);
                pincel.modelo.dibujar(&lienzo.cola, &mut pase, &[instancia]);
            }
        }
    }
}
