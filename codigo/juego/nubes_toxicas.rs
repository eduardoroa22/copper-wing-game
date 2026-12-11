use glam::Vec3;

use crate::motor::Resplandor;

const TAMANIO_INICIAL_DE_NUBE: f32 = 2.0;
const TAMANIO_FINAL_DE_NUBE: f32 = 8.5;
const CRECIMIENTO_DE_NUBE: f32 = 1.6;
const CAIDA_DE_NUBE: f32 = 1.5;
const BOCANADAS: [(Vec3, f32); 4] = [
    (Vec3::new(0.0, 0.0, 0.0), 1.0),
    (Vec3::new(0.55, 0.3, 0.2), 0.75),
    (Vec3::new(-0.5, -0.15, -0.3), 0.8),
    (Vec3::new(0.1, 0.45, -0.2), 0.6),
];
const COLOR_DEL_HUMO: [f32; 3] = [0.62, 0.68, 0.48];
const COBERTURA_DEL_HUMO: f32 = 0.8;
const VIDA_DEL_HUMO: f32 = 3.5;

struct Nube {
    posicion: Vec3,
    edad: f32,
}

#[derive(Default)]
pub struct NubesToxicas {
    nubes: Vec<Nube>,
}

impl NubesToxicas {
    pub fn soltar(&mut self, posicion: Vec3) {
        self.nubes.push(Nube {
            posicion,
            edad: 0.0,
        });
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32, limite_trasero: f32) {
        for nube in &mut self.nubes {
            nube.posicion.z += velocidad_de_avance * delta;
            nube.posicion.y -= CAIDA_DE_NUBE * delta;
            nube.edad += delta;
        }
        self.nubes.retain(|nube| nube.posicion.z <= limite_trasero);
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.nubes.iter().flat_map(|nube| {
            let crecimiento = (nube.edad / CRECIMIENTO_DE_NUBE).min(1.0);
            let radio = TAMANIO_INICIAL_DE_NUBE
                + (TAMANIO_FINAL_DE_NUBE - TAMANIO_INICIAL_DE_NUBE) * crecimiento;
            let desvanecido = (1.0 - nube.edad / VIDA_DEL_HUMO).clamp(0.0, 1.0);
            BOCANADAS.iter().map(move |(desvio, tamanio)| {
                let [rojo, verde, azul] = COLOR_DEL_HUMO;
                let cobertura = COBERTURA_DEL_HUMO * desvanecido;
                Resplandor::redondo(
                    nube.posicion + *desvio * radio,
                    radio * tamanio,
                    [
                        rojo * cobertura,
                        verde * cobertura,
                        azul * cobertura,
                        cobertura,
                    ],
                )
            })
        })
    }
}
