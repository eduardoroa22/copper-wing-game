use super::lienzo::Lienzo;
use super::tuberias;

pub struct CapaDeReescalado {
    tuberia: wgpu::RenderPipeline,
}

impl CapaDeReescalado {
    pub fn crear(lienzo: &Lienzo) -> Self {
        Self {
            tuberia: tuberias::crear_tuberia_de_reescalado(
                &lienzo.dispositivo,
                lienzo.formato(),
                lienzo.muestras(),
                &[Some(lienzo.disposicion_de_reescalado())],
            ),
        }
    }

    pub fn dibujar(&self, pase: &mut wgpu::RenderPass, grupo: &wgpu::BindGroup) {
        pase.set_pipeline(&self.tuberia);
        pase.set_bind_group(0, grupo, &[]);
        pase.draw(0..3, 0..1);
    }
}
