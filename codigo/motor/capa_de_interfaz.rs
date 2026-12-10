use bytemuck::{Pod, Zeroable};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use super::escena::{Interfaz, Panel, Transmision};
use super::tablero::escala_del_tablero;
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
    caja: [f32; 4],
    placa: [f32; 4],
    animo: [f32; 4],
    panel: [f32; 4],
    resaltado: [f32; 4],
}

pub struct CapaDeInterfaz {
    tuberia: wgpu::RenderPipeline,
    bufer: wgpu::Buffer,
    grupo: wgpu::BindGroup,
}

fn datos_de(interfaz: &Interfaz, aspecto: f32) -> DatosDeInterfaz {
    let reservas = interfaz.reservas;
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
            escala_del_tablero(aspecto),
        ],
        marcadores: [
            interfaz.marcador as f32,
            interfaz.marcador_secundario as f32,
            aspecto,
            interfaz.barra_superior,
        ],
        velo: interfaz.velo,
        reservas: [
            reservas[0].0,
            reservas[0].1 as f32,
            reservas[1].0,
            reservas[1].1 as f32,
        ],
        ..DatosDeInterfaz::zeroed()
    };
    let datos = match &interfaz.transmision {
        Some(transmision) => con_transmision(datos, transmision, aspecto),
        None => datos,
    };
    match &interfaz.panel {
        Some(panel) => con_panel(datos, panel),
        None => datos,
    }
}

fn con_transmision(
    datos: DatosDeInterfaz,
    transmision: &Transmision,
    aspecto: f32,
) -> DatosDeInterfaz {
    let [rojo, verde, azul] = transmision.color;
    DatosDeInterfaz {
        retrato: transmision.retrato.en_pantalla(aspecto),
        caja: transmision.caja.en_pantalla(aspecto),
        placa: transmision.placa.en_pantalla(aspecto),
        animo: [rojo, verde, azul, transmision.tiempo.max(0.001)],
        ..datos
    }
}

fn con_panel(datos: DatosDeInterfaz, panel: &Panel) -> DatosDeInterfaz {
    DatosDeInterfaz {
        panel: [
            panel.centro.x,
            panel.centro.y,
            panel.medio_tamanio.x,
            panel.medio_tamanio.y,
        ],
        resaltado: [
            panel.resaltado.unwrap_or(0.0),
            f32::from(panel.resaltado.is_some()),
            0.0,
            0.0,
        ],
        ..datos
    }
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
        let datos = datos_de(interfaz, aspecto);
        cola.write_buffer(&self.bufer, 0, bytemuck::bytes_of(&datos));
        pase.set_pipeline(&self.tuberia);
        pase.set_bind_group(0, &self.grupo, &[]);
        pase.draw(0..3, 0..1);
    }
}
