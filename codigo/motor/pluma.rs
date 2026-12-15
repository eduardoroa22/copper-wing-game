use bytemuck::{Pod, Zeroable};
use glam::Vec3;

const MUESTRAS_HABITUALES: u32 = 10;
const TURBULENCIA_HABITUAL: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pluma {
    pub base: Vec3,
    pub eje: Vec3,
    pub radio: f32,
    pub color: [f32; 4],
    pub fase: f32,
    pub turbulencia: f32,
    pub muestras: u32,
}

impl Pluma {
    pub fn nueva(base: Vec3, eje: Vec3, radio: f32, color: [f32; 4]) -> Self {
        Self {
            base,
            eje,
            radio,
            color,
            fase: 0.0,
            turbulencia: TURBULENCIA_HABITUAL,
            muestras: MUESTRAS_HABITUALES,
        }
    }

    pub fn con_fase(self, fase: f32) -> Self {
        Self { fase, ..self }
    }

    pub fn con_turbulencia(self, turbulencia: f32) -> Self {
        Self {
            turbulencia,
            ..self
        }
    }

    pub fn con_muestras(self, muestras: u32) -> Self {
        Self {
            muestras: muestras.max(1),
            ..self
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct DatosDePluma {
    base_y_radio: [f32; 4],
    eje_y_fase: [f32; 4],
    color: [f32; 4],
    forma: [f32; 4],
}

impl From<&Pluma> for DatosDePluma {
    fn from(pluma: &Pluma) -> Self {
        Self {
            base_y_radio: pluma.base.extend(pluma.radio).to_array(),
            eje_y_fase: pluma.eje.extend(pluma.fase).to_array(),
            color: pluma.color,
            forma: [pluma.turbulencia, pluma.muestras as f32, 0.0, 0.0],
        }
    }
}

const ATRIBUTOS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
    0 => Float32x4,
    1 => Float32x4,
    2 => Float32x4,
    3 => Float32x4
];

pub fn disposicion_de_plumas() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: size_of::<DatosDePluma>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &ATRIBUTOS,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DatosDePluma, Pluma};
    use glam::Vec3;

    #[test]
    fn los_datos_llevan_radio_fase_y_muestras() {
        let pluma = Pluma::nueva(Vec3::ONE, Vec3::Z * 3.0, 0.5, [1.0; 4])
            .con_fase(2.0)
            .con_muestras(0);
        let datos = DatosDePluma::from(&pluma);
        assert_eq!(datos.base_y_radio, [1.0, 1.0, 1.0, 0.5]);
        assert_eq!(datos.eje_y_fase, [0.0, 0.0, 3.0, 2.0]);
        assert_eq!(datos.forma[1], 1.0);
    }
}
