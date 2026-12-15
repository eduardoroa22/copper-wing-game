use std::sync::Arc;

use winit::window::Window;

use super::adaptador::{Eleccion, elegir, pedir_adaptador, pedir_dispositivo};
use super::calidad::Calidad;
use super::lamina::{Intermedia, Lamina, Medidas, Muestreo};
use super::laminas_de_brillo::LaminasDeBrillo;
use super::textura::crear_muestreador_de_reescalado;
use super::tuberias::crear_disposicion_de_textura;
use crate::utilidades::Resultado;

pub struct Lienzo {
    superficie: wgpu::Surface<'static>,
    configuracion: wgpu::SurfaceConfiguration,
    eleccion: Eleccion,
    calidad: Calidad,
    muestreo: Muestreo,
    lamina: Lamina,
    intermedia: Option<Intermedia>,
    brillo: Option<LaminasDeBrillo>,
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
        let adaptador = pedir_adaptador(&instancia, &superficie)?;
        let (dispositivo, cola) = pedir_dispositivo(&adaptador)?;
        let mut configuracion = superficie
            .get_default_config(&adaptador, tamanio.width.max(1), tamanio.height.max(1))
            .ok_or("la tarjeta grafica no puede dibujar en esta ventana")?;
        configuracion.format = elegir_formato(&superficie.get_capabilities(&adaptador))
            .unwrap_or(configuracion.format);
        superficie.configure(&dispositivo, &configuracion);
        let eleccion = elegir(&adaptador, configuracion.format);
        let calidad = eleccion.resolver(None);
        let muestreo = Muestreo {
            disposicion: crear_disposicion_de_textura(&dispositivo),
            muestreador: crear_muestreador_de_reescalado(&dispositivo),
        };
        let medidas = Medidas {
            formato: configuracion.format,
            muestras: eleccion.muestras_de(calidad),
            ancho: configuracion.width,
            alto: configuracion.height,
        };
        let mut lienzo = Self {
            lamina: Lamina::crear(&dispositivo, medidas),
            superficie,
            configuracion,
            eleccion,
            calidad,
            muestreo,
            intermedia: None,
            brillo: None,
            dispositivo,
            cola,
        };
        lienzo.rehacer_laminas();
        lienzo.anunciar();
        Ok(lienzo)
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
        self.rehacer_laminas();
    }

    pub fn fijar_calidad(&mut self, preferencia: Option<Calidad>) -> Calidad {
        let calidad = self.eleccion.resolver(preferencia);
        if calidad != self.calidad {
            self.calidad = calidad;
            self.rehacer_laminas();
            self.anunciar();
        }
        calidad
    }

    fn rehacer_laminas(&mut self) {
        let medidas = Medidas {
            formato: self.configuracion.format,
            muestras: self.muestras(),
            ancho: self.configuracion.width,
            alto: self.configuracion.height,
        };
        self.lamina = Lamina::crear(&self.dispositivo, medidas);
        let (ancho, alto) = self.tamanio_interno();
        let con_brillo = self.calidad.tiene_brillo();
        let reescala = con_brillo || (ancho, alto) != (medidas.ancho, medidas.alto);
        self.intermedia = reescala.then(|| {
            let interna = Medidas {
                ancho,
                alto,
                ..medidas
            };
            Intermedia::crear(&self.dispositivo, &self.muestreo, interna)
        });
        self.brillo = con_brillo.then(|| {
            let ventana = (medidas.ancho, medidas.alto);
            LaminasDeBrillo::crear(&self.dispositivo, &self.muestreo, medidas.formato, ventana)
        });
    }

    fn tamanio_interno(&self) -> (u32, u32) {
        let lado_maximo = self.dispositivo.limits().max_texture_dimension_2d;
        self.calidad.tamanio_interno(
            self.configuracion.width,
            self.configuracion.height,
            lado_maximo,
        )
    }

    fn anunciar(&self) {
        let (ancho, alto) = self.tamanio_interno();
        eprintln!(
            "copper-wing: calidad {} a {ancho}x{alto} para {}x{} con {} muestras",
            self.calidad.nombre(),
            self.configuracion.width,
            self.configuracion.height,
            self.muestras(),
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

    pub fn muestras(&self) -> u32 {
        self.eleccion.muestras_de(self.calidad)
    }

    pub fn calidad(&self) -> Calidad {
        self.calidad
    }

    pub fn disposicion_de_reescalado(&self) -> &wgpu::BindGroupLayout {
        &self.muestreo.disposicion
    }

    pub fn tamanio_del_mundo(&self) -> (f32, f32) {
        let (ancho, alto) = self.tamanio_interno();
        (ancho as f32, alto as f32)
    }

    pub fn tamanio(&self) -> (f32, f32) {
        (
            self.configuracion.width as f32,
            self.configuracion.height as f32,
        )
    }

    pub fn abrir_pase_final<'a>(
        &self,
        codificador: &'a mut wgpu::CommandEncoder,
        cuadro: &Cuadro,
        carga: wgpu::LoadOp<wgpu::Color>,
    ) -> wgpu::RenderPass<'a> {
        self.lamina.abrir_pase(codificador, &cuadro.color, carga)
    }

    pub fn abrir_pase_del_mundo<'a>(
        &self,
        codificador: &'a mut wgpu::CommandEncoder,
        cuadro: &Cuadro,
    ) -> wgpu::RenderPass<'a> {
        match &self.intermedia {
            Some(intermedia) => intermedia.abrir_pase(codificador),
            None => {
                self.abrir_pase_final(codificador, cuadro, wgpu::LoadOp::Clear(wgpu::Color::BLACK))
            }
        }
    }

    pub fn laminas_de_brillo(&self) -> Option<&LaminasDeBrillo> {
        self.brillo.as_ref()
    }

    pub fn grupo_intermedio(&self) -> Option<&wgpu::BindGroup> {
        self.intermedia.as_ref().map(|intermedia| &intermedia.grupo)
    }
}

fn elegir_formato(capacidades: &wgpu::SurfaceCapabilities) -> Option<wgpu::TextureFormat> {
    capacidades
        .formats
        .iter()
        .copied()
        .find(|formato| formato.has_srgb_suffix())
}
