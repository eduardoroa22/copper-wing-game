use bytemuck::{Pod, Zeroable};

use super::escena::Escena;
use super::galeria::Galeria;
use super::ilustracion::{destino_del_astro, ventana_de_uv};
use super::tuberias;

const ILUSTRACIONES_MAXIMAS: usize = 9;
const RANURAS_DEL_ASTRO: u32 = 2;
const VERTICES_DEL_CUADRO: u32 = 6;
const IMAGEN_ENTERA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
const ATRIBUTOS: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DatosDeIlustracion {
    destino: [f32; 4],
    ventana: [f32; 4],
    ajustes: [f32; 4],
}

pub struct CapaDeIlustraciones {
    pantalla: wgpu::RenderPipeline,
    astro: wgpu::RenderPipeline,
    bufer: wgpu::Buffer,
}

pub struct Lote<'a> {
    astro: Option<&'a wgpu::BindGroup>,
    pantalla: Vec<&'a wgpu::BindGroup>,
    astros: u32,
}

pub struct Disposiciones<'a> {
    pub camara: &'a wgpu::BindGroupLayout,
    pub textura: &'a wgpu::BindGroupLayout,
}

fn reflejar([izquierda, abajo, derecha, arriba]: [f32; 4], escena: &Escena) -> [f32; 4] {
    let horizonte = escena.ambiente.cielo.horizonte(escena.camara.campo_visual);
    [
        izquierda,
        2.0 * horizonte - abajo,
        derecha,
        2.0 * horizonte - arriba,
    ]
}

impl CapaDeIlustraciones {
    pub fn crear(
        dispositivo: &wgpu::Device,
        destino: (wgpu::TextureFormat, u32),
        disposiciones: Disposiciones,
    ) -> Self {
        let bufers = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<DatosDeIlustracion>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &ATRIBUTOS,
        })];
        let grupos = [Some(disposiciones.camara), Some(disposiciones.textura)];
        let crear = |del_astro| {
            tuberias::crear_tuberia_de_ilustraciones(
                dispositivo,
                destino,
                del_astro,
                &grupos,
                &bufers,
            )
        };
        Self {
            pantalla: crear(false),
            astro: crear(true),
            bufer: dispositivo.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (ILUSTRACIONES_MAXIMAS * size_of::<DatosDeIlustracion>())
                    as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
        }
    }

    pub fn preparar<'a>(
        &self,
        cola: &wgpu::Queue,
        escena: &Escena,
        galeria: &'a Galeria,
        aspecto: f32,
    ) -> Lote<'a> {
        let mut datos = vec![DatosDeIlustracion::zeroed(); RANURAS_DEL_ASTRO as usize];
        let astro = escena
            .astro
            .as_ref()
            .filter(|astro| astro.visibilidad > 0.0)
            .and_then(|astro| {
                let textura = galeria.textura(astro.id)?;
                datos[0] = DatosDeIlustracion {
                    destino: destino_del_astro(astro, &escena.camara, aspecto),
                    ventana: IMAGEN_ENTERA,
                    ajustes: [
                        astro.visibilidad.min(1.0),
                        f32::from(u8::from(textura.tiene_transparencia)),
                        0.0,
                        0.0,
                    ],
                };
                datos[1] = DatosDeIlustracion {
                    destino: reflejar(datos[0].destino, escena),
                    ..datos[0]
                };
                Some(&textura.grupo)
            });
        let mut pantalla = Vec::new();
        let visibles = escena
            .ilustraciones()
            .iter()
            .filter(|ilustracion| ilustracion.opacidad > 0.0);
        for ilustracion in visibles {
            let Some(textura) = galeria.textura(ilustracion.id) else {
                continue;
            };
            if datos.len() >= ILUSTRACIONES_MAXIMAS {
                break;
            }
            let aspecto_del_destino = ilustracion.aspecto_del_destino(aspecto);
            datos.push(DatosDeIlustracion {
                destino: ilustracion.destino_en_pantalla(aspecto),
                ventana: ventana_de_uv(ilustracion, textura.aspecto, aspecto_del_destino),
                ajustes: [ilustracion.opacidad.min(1.0), 0.0, 0.0, 0.0],
            });
            pantalla.push(&textura.grupo);
        }
        if astro.is_some() || !pantalla.is_empty() {
            cola.write_buffer(&self.bufer, 0, bytemuck::cast_slice(&datos));
        }
        Lote {
            astro,
            pantalla,
            astros: if escena.ambiente.agua.is_some() {
                RANURAS_DEL_ASTRO
            } else {
                1
            },
        }
    }

    pub fn dibujar_astro(&self, pase: &mut wgpu::RenderPass, lote: &Lote) {
        if let Some(grupo) = lote.astro {
            pase.set_pipeline(&self.astro);
            pase.set_vertex_buffer(0, self.bufer.slice(..));
            pase.set_bind_group(1, grupo, &[]);
            pase.draw(0..VERTICES_DEL_CUADRO, 0..lote.astros);
        }
    }

    pub fn dibujar_pantalla(
        &self,
        pase: &mut wgpu::RenderPass,
        lote: &Lote,
        camara: &wgpu::BindGroup,
    ) {
        if lote.pantalla.is_empty() {
            return;
        }
        pase.set_pipeline(&self.pantalla);
        pase.set_bind_group(0, camara, &[]);
        pase.set_vertex_buffer(0, self.bufer.slice(..));
        for (indice, grupo) in lote.pantalla.iter().enumerate() {
            let ranura = indice as u32 + RANURAS_DEL_ASTRO;
            pase.set_bind_group(1, *grupo, &[]);
            pase.draw(0..VERTICES_DEL_CUADRO, ranura..ranura + 1);
        }
    }
}
