use bytemuck::{Pod, Zeroable};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::escena::Interfaz;
use super::tuberias;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DatosDeInterfaz {
    bordes: [f32; 4],
    estado: [f32; 4],
    secundaria: [f32; 4],
    marcadores: [f32; 4],
    velo: [f32; 4],
    reservas: [f32; 4],
    retrato: [f32; 4],
    marco: [f32; 4],
}

pub struct CapaDeInterfaz {
    tuberia: wgpu::RenderPipeline,
    bufer: wgpu::Buffer,
    grupo: wgpu::BindGroup,
}

impl CapaDeInterfaz {
    pub fn crear(dispositivo: &wgpu::Device, formato: wgpu::TextureFormat, muestras: u32) -> Self {
        let disposicion = tuberias::crear_disposicion_de_uniforme(dispositivo);
        let bufer = dispositivo.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&DatosDeInterfaz::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let grupo = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &disposicion,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: bufer.as_entire_binding(),
            }],
        });
        Self {
            tuberia: tuberias::crear_tuberia_de_interfaz(
                dispositivo,
                formato,
                muestras,
                &[Some(&disposicion)],
            ),
            bufer,
            grupo,
        }
    }

    pub fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        interfaz: &Interfaz,
        aspecto: f32,
    ) {
        let datos = DatosDeInterfaz {
            bordes: interfaz.avisos_de_borde,
            estado: [
                interfaz.destello,
                interfaz.barra,
                interfaz.segmentos_de_barra as f32,
                interfaz.franjas_de_cine,
            ],
            secundaria: [
                interfaz.barra_secundaria,
                f32::from(interfaz.alerta_secundaria),
                f32::from(interfaz.oculta_indicadores),
                0.0,
            ],
            marcadores: [
                interfaz.marcador as f32,
                interfaz.marcador_secundario as f32,
                aspecto,
                interfaz.barra_superior,
            ],
            velo: interfaz.velo,
            reservas: [
                interfaz.reservas[0].0,
                interfaz.reservas[0].1 as f32,
                interfaz.reservas[1].0,
                interfaz.reservas[1].1 as f32,
            ],
            retrato: [0.0; 4],
            marco: [0.0; 4],
        };
        let (retrato, marco) = match interfaz.marco_de_retrato {
            Some(([izquierda, arriba, ancho, alto], [rojo, verde, azul])) => (
                [
                    izquierda * 2.0 - 1.0,
                    1.0 - (arriba + alto) * 2.0,
                    (izquierda + ancho) * 2.0 - 1.0,
                    1.0 - arriba * 2.0,
                ],
                [rojo, verde, azul, 1.0],
            ),
            None => ([0.0; 4], [0.0; 4]),
        };
        let datos = DatosDeInterfaz {
            retrato,
            marco,
            ..datos
        };
        cola.write_buffer(&self.bufer, 0, bytemuck::bytes_of(&datos));
        pase.set_pipeline(&self.tuberia);
        pase.set_bind_group(0, &self.grupo, &[]);
        pase.draw(0..3, 0..1);
    }
}
