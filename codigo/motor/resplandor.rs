use bytemuck::{Pod, Zeroable};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Resplandor {
    pub centro: Vec3,
    pub eje: Vec3,
    pub radio: f32,
    pub color: [f32; 4],
    pub nucleo: [f32; 4],
    pub en_el_suelo: bool,
}

impl Resplandor {
    pub fn redondo(centro: Vec3, radio: f32, color: [f32; 4]) -> Self {
        Self {
            centro,
            eje: Vec3::ZERO,
            radio,
            color,
            nucleo: [0.0; 4],
            en_el_suelo: false,
        }
    }

    #[allow(dead_code)]
    pub fn en_el_suelo(self) -> Self {
        Self {
            en_el_suelo: true,
            ..self
        }
    }

    pub fn alargado(self, eje: Vec3) -> Self {
        Self { eje, ..self }
    }

    pub fn con_nucleo(self, color: [f32; 3], tamanio: f32) -> Self {
        Self {
            nucleo: [color[0], color[1], color[2], tamanio],
            ..self
        }
    }

    pub fn atenuado(self, factor: f32) -> Self {
        let [rojo, verde, azul, cobertura] = self.color;
        Self {
            color: [
                rojo * factor,
                verde * factor,
                azul * factor,
                cobertura * factor,
            ],
            ..self
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct DatosDeResplandor {
    centro_y_radio: [f32; 4],
    eje: [f32; 4],
    color: [f32; 4],
    nucleo: [f32; 4],
}

impl From<&Resplandor> for DatosDeResplandor {
    fn from(resplandor: &Resplandor) -> Self {
        Self {
            centro_y_radio: resplandor.centro.extend(resplandor.radio).to_array(),
            eje: resplandor
                .eje
                .extend(f32::from(resplandor.en_el_suelo))
                .to_array(),
            color: resplandor.color,
            nucleo: resplandor.nucleo,
        }
    }
}

const ATRIBUTOS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    0 => Float32x4,
    1 => Float32x4,
    2 => Float32x4,
    3 => Float32x4
];

pub fn disposicion_de_resplandores() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<DatosDeResplandor>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATRIBUTOS,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DatosDeResplandor, Resplandor};
    use glam::Vec3;

    #[test]
    fn atenuar_baja_el_color_y_la_cobertura_pero_no_el_nucleo() {
        let resplandor = Resplandor::redondo(Vec3::ZERO, 2.0, [1.0, 0.5, 0.2, 0.8])
            .con_nucleo([1.0, 1.0, 1.0], 0.3)
            .atenuado(0.5);
        assert_eq!(resplandor.color, [0.5, 0.25, 0.1, 0.4]);
        assert_eq!(resplandor.nucleo, [1.0, 1.0, 1.0, 0.3]);
    }

    #[test]
    fn el_resplandor_en_el_suelo_marca_el_eje() {
        let redondo = Resplandor::redondo(Vec3::ZERO, 2.0, [1.0; 4]);
        assert_eq!(DatosDeResplandor::from(&redondo).eje[3], 0.0);
        let tendido = redondo.alargado(Vec3::X).en_el_suelo();
        assert_eq!(DatosDeResplandor::from(&tendido).eje, [1.0, 0.0, 0.0, 1.0]);
    }
}
