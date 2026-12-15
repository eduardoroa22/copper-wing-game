use super::laminas_de_brillo::LaminasDeBrillo;
use super::lienzo::Lienzo;
use super::plano::Plano;
use super::tuberias::{FRAGMENTO_COMUN, SOMBREADOR_DE_REESCALADO};

pub const SOMBREADOR_DE_EXTRACCION: &str = concat!(
    include_str!("../../sombreadores/brillo_comun.wgsl"),
    include_str!("../../sombreadores/brillo_extraer.wgsl"),
);
pub const SOMBREADOR_HORIZONTAL: &str = concat!(
    include_str!("../../sombreadores/brillo_comun.wgsl"),
    include_str!("../../sombreadores/brillo_difuso.wgsl"),
    include_str!("../../sombreadores/brillo_horizontal.wgsl"),
);
pub const SOMBREADOR_VERTICAL: &str = concat!(
    include_str!("../../sombreadores/brillo_comun.wgsl"),
    include_str!("../../sombreadores/brillo_difuso.wgsl"),
    include_str!("../../sombreadores/brillo_vertical.wgsl"),
);
const SUMA_SIN_QUEMAR: wgpu::BlendComponent = wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::One,
    dst_factor: wgpu::BlendFactor::OneMinusSrc,
    operation: wgpu::BlendOperation::Add,
};

pub struct CapaDeBrillo {
    extraccion: wgpu::RenderPipeline,
    horizontal: wgpu::RenderPipeline,
    vertical: wgpu::RenderPipeline,
    suma: wgpu::RenderPipeline,
}

impl CapaDeBrillo {
    pub fn crear(lienzo: &Lienzo) -> Self {
        let disposiciones = [Some(lienzo.disposicion_de_reescalado())];
        let plano = |codigo, muestras, mezcla| Plano {
            muestras,
            codigo,
            entrada: "vertice",
            formato: lienzo.formato(),
            disposiciones: &disposiciones,
            bufers: &[],
            fragmento: FRAGMENTO_COMUN,
            caras_ocultas: None,
            escribe_profundidad: false,
            comparacion: wgpu::CompareFunction::Always,
            mezcla,
        };
        let pasada = |codigo| plano(codigo, 1, None).construir_sin_profundidad(&lienzo.dispositivo);
        let suma = wgpu::BlendState {
            color: SUMA_SIN_QUEMAR,
            alpha: wgpu::BlendComponent::OVER,
        };
        Self {
            extraccion: pasada(SOMBREADOR_DE_EXTRACCION),
            horizontal: pasada(SOMBREADOR_HORIZONTAL),
            vertical: pasada(SOMBREADOR_VERTICAL),
            suma: plano(SOMBREADOR_DE_REESCALADO, lienzo.muestras(), Some(suma))
                .construir(&lienzo.dispositivo),
        }
    }

    pub fn preparar(
        &self,
        codificador: &mut wgpu::CommandEncoder,
        mundo: &wgpu::BindGroup,
        laminas: &LaminasDeBrillo,
    ) {
        let mut origen = mundo;
        let mut tuberia = &self.extraccion;
        for nivel in &laminas.niveles {
            nivel.vuelta.pintar(codificador, tuberia, origen);
            nivel
                .ida
                .pintar(codificador, &self.horizontal, &nivel.vuelta.grupo);
            nivel
                .vuelta
                .pintar(codificador, &self.vertical, &nivel.ida.grupo);
            origen = &nivel.vuelta.grupo;
            tuberia = &self.horizontal;
        }
    }

    pub fn sumar(&self, pase: &mut wgpu::RenderPass, laminas: &LaminasDeBrillo) {
        pase.set_pipeline(&self.suma);
        for nivel in &laminas.niveles {
            pase.set_bind_group(0, &nivel.vuelta.grupo, &[]);
            pase.draw(0..3, 0..1);
        }
    }
}
