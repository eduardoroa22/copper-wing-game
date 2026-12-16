use bytemuck::{Pod, Zeroable};

use super::{Ambiente, Camara};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct DatosDeCamara {
    vista_proyeccion: [[f32; 4]; 4],
    posicion: [f32; 4],
    luz: [f32; 4],
    niebla: [f32; 4],
    pantalla: [f32; 4],
    cielo: [f32; 4],
    agua: [f32; 4],
}

impl DatosDeCamara {
    pub fn desde(camara: &Camara, ambiente: &Ambiente, ancho: f32, alto: f32) -> Self {
        Self {
            vista_proyeccion: camara.vista_proyeccion(ancho / alto).to_cols_array_2d(),
            posicion: camara.posicion.extend(1.0).to_array(),
            luz: ambiente
                .direccion_de_luz
                .extend(ambiente.interior)
                .to_array(),
            niebla: ambiente
                .color_de_niebla
                .extend(ambiente.distancia_de_niebla)
                .to_array(),
            pantalla: [ancho, alto, ambiente.tormenta, ambiente.banco_de_niebla],
            cielo: ambiente.cielo.datos(camara.campo_visual),
            agua: ambiente.agua.map_or([0.0; 4], |agua| agua.datos()),
        }
    }
}
