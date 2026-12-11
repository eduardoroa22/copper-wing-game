use std::path::PathBuf;

use super::carga_de_ilustraciones::{ImagenCargada, cargar_imagen};
use super::ilustracion::IdIlustracion;
use super::lienzo::Lienzo;
use super::recursos::ruta_de_textura;
use super::textura::crear_vista_de_color;
use super::tuberias::crear_disposicion_de_textura;

pub struct TexturaDeIlustracion {
    pub grupo: wgpu::BindGroup,
    pub aspecto: f32,
    pub tiene_transparencia: bool,
}

struct Entrada {
    ruta: PathBuf,
    lado_maximo: u32,
    textura: Option<TexturaDeIlustracion>,
}

pub struct Galeria {
    disposicion: wgpu::BindGroupLayout,
    muestreador: wgpu::Sampler,
    entradas: Vec<Entrada>,
}

impl Galeria {
    pub fn crear(dispositivo: &wgpu::Device) -> Self {
        Self {
            disposicion: crear_disposicion_de_textura(dispositivo),
            muestreador: dispositivo.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            entradas: Vec::new(),
        }
    }

    pub fn registrar(&mut self, lienzo: &Lienzo, nombre: &str) -> IdIlustracion {
        let mut entrada = Entrada {
            ruta: ruta_de_textura(nombre),
            lado_maximo: 0,
            textura: None,
        };
        self.cargar(lienzo, &mut entrada);
        self.entradas.push(entrada);
        IdIlustracion(self.entradas.len() - 1)
    }

    pub fn ajustar_a_la_calidad(&mut self, lienzo: &Lienzo) {
        let mut entradas = std::mem::take(&mut self.entradas);
        for entrada in &mut entradas {
            if entrada.lado_maximo != lado_maximo_de(lienzo) {
                self.cargar(lienzo, entrada);
            }
        }
        self.entradas = entradas;
    }

    pub fn disposicion(&self) -> &wgpu::BindGroupLayout {
        &self.disposicion
    }

    pub fn textura(&self, id: IdIlustracion) -> Option<&TexturaDeIlustracion> {
        self.entradas.get(id.0)?.textura.as_ref()
    }

    fn cargar(&self, lienzo: &Lienzo, entrada: &mut Entrada) {
        entrada.lado_maximo = lado_maximo_de(lienzo);
        entrada.textura = None;
        entrada.textura = cargar_imagen(&entrada.ruta, entrada.lado_maximo)
            .map(|cargada| self.subir(lienzo, cargada));
    }

    fn subir(&self, lienzo: &Lienzo, cargada: ImagenCargada) -> TexturaDeIlustracion {
        let vista = crear_vista_de_color(&lienzo.dispositivo, &lienzo.cola, &cargada.imagen);
        let grupo = lienzo
            .dispositivo
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &self.disposicion,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&vista),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.muestreador),
                    },
                ],
            });
        TexturaDeIlustracion {
            grupo,
            aspecto: cargada.imagen.ancho as f32 / cargada.imagen.alto.max(1) as f32,
            tiene_transparencia: cargada.tiene_transparencia,
        }
    }
}

fn lado_maximo_de(lienzo: &Lienzo) -> u32 {
    lienzo
        .calidad()
        .lado_maximo_de_ilustracion()
        .min(lienzo.dispositivo.limits().max_texture_dimension_2d)
}
