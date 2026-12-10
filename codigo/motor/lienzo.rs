use std::sync::Arc;

use winit::window::Window;

use super::textura::{crear_vista_de_profundidad, crear_vista_multimuestra};
use crate::utilidades::Resultado;

pub struct Lienzo {
    superficie: wgpu::Surface<'static>,
    configuracion: wgpu::SurfaceConfiguration,
    profundidad: wgpu::TextureView,
    multimuestra: wgpu::TextureView,
    pub dispositivo: wgpu::Device,
    pub cola: wgpu::Queue,
}

pub struct Cuadro {
    pub textura: wgpu::SurfaceTexture,
    pub color: wgpu::TextureView,
}

impl Lienzo {
    pub fn crear(ventana: Arc<Window>) -> Resultado<Self> {
        let tamanio = ventana.inner_size();
        let instancia = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let superficie = instancia.create_surface(ventana)?;
        let adaptador =
            pollster::block_on(instancia.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&superficie),
                ..Default::default()
            }))?;
        let (dispositivo, cola) =
            pollster::block_on(adaptador.request_device(&wgpu::DeviceDescriptor::default()))?;
        let mut configuracion = superficie
            .get_default_config(&adaptador, tamanio.width.max(1), tamanio.height.max(1))
            .ok_or("la tarjeta grafica no puede dibujar en esta ventana")?;
        configuracion.format = elegir_formato(&superficie.get_capabilities(&adaptador))
            .unwrap_or(configuracion.format);
        superficie.configure(&dispositivo, &configuracion);
        let profundidad =
            crear_vista_de_profundidad(&dispositivo, configuracion.width, configuracion.height);
        let multimuestra = crear_vista_multimuestra(
            &dispositivo,
            configuracion.format,
            configuracion.width,
            configuracion.height,
        );
        Ok(Self {
            superficie,
            configuracion,
            profundidad,
            multimuestra,
            dispositivo,
            cola,
        })
    }

    pub fn redimensionar(&mut self, ancho: u32, alto: u32) {
        if ancho == 0 || alto == 0 {
            return;
        }
        self.configuracion.width = ancho;
        self.configuracion.height = alto;
        self.reconfigurar();
    }

    pub fn reconfigurar(&mut self) {
        self.superficie
            .configure(&self.dispositivo, &self.configuracion);
        self.profundidad = crear_vista_de_profundidad(
            &self.dispositivo,
            self.configuracion.width,
            self.configuracion.height,
        );
        self.multimuestra = crear_vista_multimuestra(
            &self.dispositivo,
            self.configuracion.format,
            self.configuracion.width,
            self.configuracion.height,
        );
    }

    pub fn siguiente_cuadro(&mut self) -> Option<Cuadro> {
        let textura = match self.superficie.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(textura)
            | wgpu::CurrentSurfaceTexture::Suboptimal(textura) => textura,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.reconfigurar();
                return None;
            }
            _ => return None,
        };
        let color = textura
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        Some(Cuadro { textura, color })
    }

    pub fn formato(&self) -> wgpu::TextureFormat {
        self.configuracion.format
    }

    pub fn tamanio(&self) -> (f32, f32) {
        (
            self.configuracion.width as f32,
            self.configuracion.height as f32,
        )
    }

    pub fn multimuestra(&self) -> &wgpu::TextureView {
        &self.multimuestra
    }

    pub fn profundidad(&self) -> &wgpu::TextureView {
        &self.profundidad
    }
}

fn elegir_formato(capacidades: &wgpu::SurfaceCapabilities) -> Option<wgpu::TextureFormat> {
    capacidades
        .formats
        .iter()
        .copied()
        .find(|formato| formato.has_srgb_suffix())
}
