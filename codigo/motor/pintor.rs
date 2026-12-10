use bytemuck::Zeroable;
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::altavoz::Altavoz;
use super::capa_de_interfaz::CapaDeInterfaz;
use super::capa_de_resplandor::CapaDeResplandor;
use super::capa_de_retrato::{CapaDeRetrato, Pincel};
use super::capa_de_texto::CapaDeTexto;
use super::datos_de_camara::DatosDeCamara;
use super::escena::{Escena, IdModelo};
use super::formas;
use super::lienzo::{Cuadro, Lienzo};
use super::modelo::DatosModelo;
use super::modelo_gpu::{MaterialCompartido, ModeloGpu};
use super::recursos::ruta_de_modelo;
use super::textura::crear_muestreador;
use super::tuberias;
use crate::utilidades::{ImagenColor, Resultado};

pub struct Pintor {
    tuberia_de_cielo: wgpu::RenderPipeline,
    tuberia_de_modelos: wgpu::RenderPipeline,
    bufer_de_camara: wgpu::Buffer,
    grupo_de_camara: wgpu::BindGroup,
    disposicion_de_textura: wgpu::BindGroupLayout,
    muestreador: wgpu::Sampler,
    modelos: Vec<ModeloGpu>,
    capa_de_resplandor: CapaDeResplandor,
    capa_de_interfaz: CapaDeInterfaz,
    capa_de_texto: CapaDeTexto,
    capa_de_retrato: CapaDeRetrato,
}

pub struct Almacen<'a> {
    pub(super) lienzo: &'a Lienzo,
    pub(super) pintor: &'a mut Pintor,
    pub altavoz: &'a mut Altavoz,
}

impl Almacen<'_> {
    pub fn cargar_modelo(&mut self, nombre: &str) -> Resultado<IdModelo> {
        let datos = DatosModelo::desde_archivo(&ruta_de_modelo(nombre))?;
        Ok(self.registrar(&datos))
    }

    pub fn crear_caja_luminosa(&mut self, color: [u8; 3]) -> IdModelo {
        let imagen = ImagenColor::lisa([color[0], color[1], color[2], 0]);
        self.registrar(&formas::caja(imagen))
    }

    pub fn crear_caja(&mut self, color: [u8; 3]) -> IdModelo {
        let imagen = ImagenColor::lisa([color[0], color[1], color[2], u8::MAX]);
        self.registrar(&formas::caja(imagen))
    }

    fn registrar(&mut self, datos: &DatosModelo) -> IdModelo {
        let material = MaterialCompartido {
            disposicion: &self.pintor.disposicion_de_textura,
            muestreador: &self.pintor.muestreador,
        };
        let modelo = ModeloGpu::crear(self.lienzo, &material, datos);
        self.pintor.modelos.push(modelo);
        IdModelo(self.pintor.modelos.len() - 1)
    }
}

impl Pintor {
    pub fn crear(lienzo: &Lienzo) -> Self {
        let dispositivo = &lienzo.dispositivo;
        let disposicion_de_camara = tuberias::crear_disposicion_de_uniforme(dispositivo);
        let disposicion_de_textura = tuberias::crear_disposicion_de_textura(dispositivo);
        let bufer_de_camara = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&DatosDeCamara::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let grupo_de_camara = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &disposicion_de_camara,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bufer_de_camara.as_entire_binding(),
            }],
        });
        Self {
            tuberia_de_cielo: tuberias::crear_tuberia_de_cielo(
                dispositivo,
                lienzo.formato(),
                &[Some(&disposicion_de_camara)],
            ),
            tuberia_de_modelos: tuberias::crear_tuberia_de_modelos(
                dispositivo,
                lienzo.formato(),
                &[Some(&disposicion_de_camara), Some(&disposicion_de_textura)],
            ),
            bufer_de_camara,
            grupo_de_camara,
            disposicion_de_textura,
            muestreador: crear_muestreador(dispositivo),
            modelos: Vec::new(),
            capa_de_resplandor: CapaDeResplandor::crear(
                dispositivo,
                lienzo.formato(),
                &disposicion_de_camara,
            ),
            capa_de_interfaz: CapaDeInterfaz::crear(dispositivo, lienzo.formato()),
            capa_de_texto: CapaDeTexto::crear(dispositivo, lienzo.formato()),
            capa_de_retrato: CapaDeRetrato::crear(dispositivo, &disposicion_de_camara),
        }
    }

    pub fn dibujar(&self, lienzo: &mut Lienzo, escena: &Escena) {
        let Some(cuadro) = lienzo.siguiente_cuadro() else {
            return;
        };
        self.enviar_camara(lienzo, escena);
        let mut codificador = lienzo
            .dispositivo
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.pintar_pase(&mut codificador, lienzo, &cuadro, escena);
        if let Some(retrato) = &escena.retrato
            && let Some(modelo) = self.modelos.get(retrato.modelo.0)
        {
            let pincel = Pincel {
                tuberia: &self.tuberia_de_modelos,
                modelo,
            };
            self.capa_de_retrato
                .pintar(&mut codificador, lienzo, &cuadro, retrato, pincel);
        }
        lienzo.cola.submit([codificador.finish()]);
        lienzo.cola.present(cuadro.textura);
    }

    fn enviar_camara(&self, lienzo: &Lienzo, escena: &Escena) {
        let (ancho, alto) = lienzo.tamanio();
        let datos = DatosDeCamara::desde(&escena.camara, &escena.ambiente, ancho, alto);
        lienzo
            .cola
            .write_buffer(&self.bufer_de_camara, 0, bytemuck::bytes_of(&datos));
    }

    fn pintar_pase(
        &self,
        codificador: &mut wgpu::CommandEncoder,
        lienzo: &Lienzo,
        cuadro: &Cuadro,
        escena: &Escena,
    ) {
        let mut pase = codificador.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: lienzo.multimuestra(),
                depth_slice: None,
                resolve_target: Some(&cuadro.color),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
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
        pase.set_bind_group(0, &self.grupo_de_camara, &[]);
        pase.set_pipeline(&self.tuberia_de_cielo);
        pase.draw(0..3, 0..1);
        pase.set_pipeline(&self.tuberia_de_modelos);
        for (indice, modelo) in self.modelos.iter().enumerate() {
            let instancias = escena.instancias_de(IdModelo(indice));
            modelo.dibujar(&lienzo.cola, &mut pase, &instancias);
        }
        self.capa_de_resplandor
            .dibujar(&lienzo.cola, &mut pase, escena.resplandores());
        let (ancho, alto) = lienzo.tamanio();
        self.capa_de_interfaz
            .dibujar(&lienzo.cola, &mut pase, &escena.interfaz, ancho / alto);
        self.capa_de_texto
            .dibujar(&lienzo.cola, &mut pase, escena.textos(), ancho / alto);
    }
}
