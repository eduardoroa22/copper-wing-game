use glam::{Mat4, Quat, Vec3};

const DURACION: f32 = 0.3;
const GROSOR: f32 = 0.07;
const SALIDA_DE_LA_TOBERA: Vec3 = Vec3::new(0.0, 0.05, 1.3);
const LARGO_MINIMO: f32 = 0.01;
const FONDO_MAXIMO: f32 = 5.0;
const FRACCION_DEL_AVANCE: f32 = 0.08;

struct Punto {
    lugar: Vec3,
    vida: f32,
}

#[derive(Default)]
pub struct Estela {
    puntos: Vec<Punto>,
}

impl Estela {
    pub fn actualizar(&mut self, nave: Option<Vec3>, velocidad_de_avance: f32, delta: f32) {
        for punto in &mut self.puntos {
            punto.lugar.z += velocidad_de_avance * FRACCION_DEL_AVANCE * delta;
            punto.vida -= delta;
        }
        self.puntos
            .retain(|punto| punto.vida > 0.0 && punto.lugar.z <= FONDO_MAXIMO);
        if let Some(lugar) = nave {
            self.puntos.push(Punto {
                lugar: lugar + SALIDA_DE_LA_TOBERA,
                vida: DURACION,
            });
        }
    }

    pub fn tramos(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.puntos.windows(2).filter_map(|pareja| {
            let (viejo, nuevo) = (&pareja[0], &pareja[1]);
            let tramo = nuevo.lugar - viejo.lugar;
            let largo = tramo.length();
            if largo < LARGO_MINIMO {
                return None;
            }
            let grosor = GROSOR * (viejo.vida / DURACION);
            Some(Mat4::from_scale_rotation_translation(
                Vec3::new(grosor, grosor, largo),
                Quat::from_rotation_arc(Vec3::Z, tramo / largo),
                viejo.lugar.midpoint(nuevo.lugar),
            ))
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DURACION, Estela};
    use glam::Vec3;

    #[test]
    fn la_estela_sigue_a_la_nave_y_se_apaga_cuando_cae() {
        let mut estela = Estela::default();
        for cuadro in 0..15 {
            let lugar = Vec3::X * cuadro as f32 * 0.2;
            estela.actualizar(Some(lugar), 70.0, 1.0 / 60.0);
        }
        assert_eq!(estela.tramos().count(), 14);
        estela.actualizar(None, 70.0, DURACION);
        assert_eq!(estela.tramos().count(), 0);
    }
}
