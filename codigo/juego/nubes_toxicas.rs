use glam::Vec3;

use crate::motor::Resplandor;

pub const COLOR_TOXICO: [f32; 3] = [0.48, 0.62, 0.16];
const TAMANIO_INICIAL_DE_NUBE: f32 = 3.0;
const TAMANIO_FINAL_DE_NUBE: f32 = 10.0;
const CRECIMIENTO_DE_NUBE: f32 = 1.2;
const CAIDA_DE_NUBE: f32 = 1.0;
const COLOR_OCRE: [f32; 3] = [0.60, 0.55, 0.13];
const COLOR_DEL_BORDE: [f32; 3] = [0.29, 0.40, 0.09];
const BOCANADAS: [(Vec3, f32, [f32; 3]); 3] = [
    (Vec3::new(0.0, 0.0, 0.0), 1.0, COLOR_OCRE),
    (Vec3::new(0.6, 0.25, 0.15), 0.8, COLOR_DEL_BORDE),
    (Vec3::new(-0.55, -0.2, -0.2), 0.85, COLOR_TOXICO),
];
const COBERTURA_DEL_HUMO: f32 = 0.85;
const VIDA_DEL_HUMO: f32 = 3.0;
const DESVANECIMIENTO: f32 = 1.0;
const DURACION_DE_LA_DISIPACION: f32 = 0.6;
const CRECIMIENTO_AL_DISIPARSE: f32 = 0.3;

struct Nube {
    posicion: Vec3,
    edad: f32,
    origen: u32,
    disipando: Option<f32>,
}

impl Nube {
    fn radio(&self) -> f32 {
        let crecimiento = (self.edad / CRECIMIENTO_DE_NUBE).min(1.0);
        let radio = TAMANIO_INICIAL_DE_NUBE
            + (TAMANIO_FINAL_DE_NUBE - TAMANIO_INICIAL_DE_NUBE) * crecimiento;
        radio * (1.0 + CRECIMIENTO_AL_DISIPARSE * self.avance_de_la_disipacion())
    }

    fn cobertura(&self) -> f32 {
        let desvanecido = ((VIDA_DEL_HUMO - self.edad) / DESVANECIMIENTO).clamp(0.0, 1.0);
        COBERTURA_DEL_HUMO * desvanecido * (1.0 - self.avance_de_la_disipacion())
    }

    fn avance_de_la_disipacion(&self) -> f32 {
        self.disipando
            .map_or(0.0, |tiempo| (tiempo / DURACION_DE_LA_DISIPACION).min(1.0))
    }

    fn sigue_viva(&self, limite_trasero: f32) -> bool {
        self.edad < VIDA_DEL_HUMO
            && self.posicion.z <= limite_trasero
            && self.avance_de_la_disipacion() < 1.0
    }
}

#[derive(Default)]
pub struct NubesToxicas {
    nubes: Vec<Nube>,
}

impl NubesToxicas {
    pub fn soltar(&mut self, posicion: Vec3, origen: u32) {
        self.nubes.push(Nube {
            posicion,
            edad: 0.0,
            origen,
            disipando: None,
        });
    }

    pub fn disipar_de(&mut self, origen: u32) {
        for nube in self.nubes.iter_mut().filter(|nube| nube.origen == origen) {
            nube.disipando.get_or_insert(0.0);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32, limite_trasero: f32) {
        for nube in &mut self.nubes {
            nube.posicion.z += velocidad_de_avance * delta;
            nube.posicion.y -= CAIDA_DE_NUBE * delta;
            nube.edad += delta;
            if let Some(tiempo) = &mut nube.disipando {
                *tiempo += delta;
            }
        }
        self.nubes.retain(|nube| nube.sigue_viva(limite_trasero));
    }

    #[cfg(test)]
    pub fn cuantas_de(&self, origen: u32) -> usize {
        self.nubes
            .iter()
            .filter(|nube| nube.origen == origen && nube.disipando.is_none())
            .count()
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.nubes.iter().flat_map(|nube| {
            let radio = nube.radio();
            let cobertura = nube.cobertura();
            BOCANADAS.iter().map(move |(desvio, tamanio, color)| {
                Resplandor::redondo(
                    nube.posicion + *desvio * radio,
                    radio * tamanio,
                    [color[0], color[1], color[2], 1.0],
                )
                .atenuado(cobertura)
            })
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DURACION_DE_LA_DISIPACION, NubesToxicas, VIDA_DEL_HUMO};
    use glam::Vec3;

    #[test]
    fn las_nubes_crecen_y_se_desvanecen_en_su_vida() {
        let mut nubes = NubesToxicas::default();
        nubes.soltar(Vec3::NEG_Z * 100.0, 1);
        let primera = nubes.humo().map(|brillo| brillo.radio).fold(0.0, f32::max);
        nubes.actualizar(0.0, 1.5, 30.0);
        let despues = nubes.humo().map(|brillo| brillo.radio).fold(0.0, f32::max);
        assert!(despues > primera * 2.0);
        nubes.actualizar(0.0, VIDA_DEL_HUMO, 30.0);
        assert_eq!(nubes.humo().count(), 0);
    }

    #[test]
    fn disipar_solo_borra_las_nubes_de_ese_fumigador() {
        let mut nubes = NubesToxicas::default();
        nubes.soltar(Vec3::NEG_Z * 100.0, 1);
        nubes.soltar(Vec3::NEG_Z * 100.0, 2);
        nubes.disipar_de(1);
        assert_eq!(nubes.cuantas_de(1), 0);
        nubes.actualizar(0.0, DURACION_DE_LA_DISIPACION + 0.01, 30.0);
        assert_eq!(nubes.cuantas_de(2), 1);
        assert_eq!(nubes.humo().count(), 3);
    }
}
