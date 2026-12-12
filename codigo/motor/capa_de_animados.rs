use super::animacion::Actuacion;
use super::escena::Escena;
use super::esqueleto::Paleta;
use super::malla::Instancia;
use super::modelo_gpu::ModeloGpu;
use super::tuberias::{crear_disposicion_de_uniforme, crear_tuberia_de_modelos};

const PUESTOS: usize = 8;
const PUESTO_DEL_RETRATO: usize = PUESTOS - 1;

pub struct CapaDeAnimados {
    tuberia: wgpu::RenderPipeline,
    paletas: wgpu::Buffer,
    grupo: wgpu::BindGroup,
    instancias: wgpu::Buffer,
}

impl CapaDeAnimados {
    pub fn crear(
        dispositivo: &wgpu::Device,
        imagen: (wgpu::TextureFormat, u32),
        camara: &wgpu::BindGroupLayout,
        textura: &wgpu::BindGroupLayout,
    ) -> Self {
        let disposicion = crear_disposicion_de_uniforme(dispositivo, true);
        let crear_bufer = |bytes_por_puesto: usize, uso| {
            dispositivo.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (PUESTOS * bytes_por_puesto) as wgpu::BufferAddress,
                usage: uso | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let paletas = crear_bufer(size_of::<Paleta>(), wgpu::BufferUsages::UNIFORM);
        let grupo = dispositivo.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &disposicion,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &paletas,
                    offset: 0,
                    size: wgpu::BufferSize::new(size_of::<Paleta>() as u64),
                }),
            }],
        });
        Self {
            tuberia: crear_tuberia_de_modelos(
                dispositivo,
                imagen,
                true,
                &[Some(camara), Some(textura), Some(&disposicion)],
            ),
            paletas,
            grupo,
            instancias: crear_bufer(size_of::<Instancia>(), wgpu::BufferUsages::VERTEX),
        }
    }

    pub fn dibujar_mundo(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        escena: &Escena,
        modelos: &[ModeloGpu],
    ) {
        for (puesto, animado) in escena
            .animados()
            .iter()
            .take(PUESTO_DEL_RETRATO)
            .enumerate()
        {
            if let Some(modelo) = modelos.get(animado.modelo.0) {
                self.dibujar(
                    cola,
                    pase,
                    puesto,
                    (modelo, &animado.actuacion, &animado.instancia),
                );
            }
        }
    }

    pub fn dibujar_retrato(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        figura: (&ModeloGpu, &Actuacion, &Instancia),
    ) {
        self.dibujar(cola, pase, PUESTO_DEL_RETRATO, figura);
    }

    fn dibujar(
        &self,
        cola: &wgpu::Queue,
        pase: &mut wgpu::RenderPass,
        puesto: usize,
        (modelo, actuacion, instancia): (&ModeloGpu, &Actuacion, &Instancia),
    ) {
        let Some(esqueleto) = modelo.esqueleto() else {
            return;
        };
        let huesos = esqueleto
            .paleta(actuacion)
            .map(|matriz| matriz.to_cols_array_2d());
        let lugar_de_la_paleta = puesto * size_of::<Paleta>();
        let lugar_de_la_instancia = (puesto * size_of::<Instancia>()) as wgpu::BufferAddress;
        cola.write_buffer(
            &self.paletas,
            lugar_de_la_paleta as wgpu::BufferAddress,
            bytemuck::cast_slice(&huesos),
        );
        cola.write_buffer(
            &self.instancias,
            lugar_de_la_instancia,
            bytemuck::bytes_of(instancia),
        );
        pase.set_pipeline(&self.tuberia);
        pase.set_bind_group(2, &self.grupo, &[lugar_de_la_paleta as u32]);
        pase.set_vertex_buffer(1, self.instancias.slice(lugar_de_la_instancia..));
        modelo.dibujar_animado(pase);
    }
}
