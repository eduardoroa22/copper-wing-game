use std::f32::consts::FRAC_PI_4;

use glam::{Mat4, Quat, Vec2, Vec3};

const RADIO: Vec2 = Vec2::new(44.0, 30.0);
const LADOS: usize = 8;
const SEPARACION: f32 = 14.0;
const FONDO: f32 = 11.0;
const GROSOR: f32 = 1.6;
const ENTRADA: f32 = -470.0;
const LIMITE_TRASERO: f32 = 25.0;
const TAMANIO_DE_LUZ: f32 = 1.3;

struct Anillo {
    profundidad: f32,
    es_par: bool,
}

#[derive(Default)]
pub struct Tunel {
    anillos: Vec<Anillo>,
    esta_abierto: bool,
    colocados: u32,
}

impl Tunel {
    pub fn abrir(&mut self) {
        self.esta_abierto = true;
    }

    pub fn cerrar(&mut self) {
        self.esta_abierto = false;
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for anillo in &mut self.anillos {
            anillo.profundidad += velocidad_de_avance * delta;
        }
        self.anillos
            .retain(|anillo| anillo.profundidad <= LIMITE_TRASERO);
        let ultimo = self.anillos.last().map(|anillo| anillo.profundidad);
        let hay_hueco = ultimo.is_none_or(|profundidad| profundidad >= ENTRADA + SEPARACION);
        if self.esta_abierto && hay_hueco {
            self.anillos.push(Anillo {
                profundidad: ultimo.map_or(ENTRADA, |profundidad| profundidad - SEPARACION),
                es_par: self.colocados.is_multiple_of(2),
            });
            self.colocados += 1;
        }
    }

    pub fn paneles(&self, pares: bool) -> impl Iterator<Item = Mat4> + '_ {
        self.anillos
            .iter()
            .filter(move |anillo| anillo.es_par == pares)
            .flat_map(|anillo| (0..LADOS).map(move |lado| panel(lado, anillo.profundidad)))
    }

    pub fn luces(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.anillos.iter().flat_map(|anillo| {
            (0..LADOS).map(move |lado| {
                Mat4::from_translation(vertice(lado).extend(anillo.profundidad))
                    * Mat4::from_scale(Vec3::splat(TAMANIO_DE_LUZ))
            })
        })
    }
}

fn vertice(lado: usize) -> Vec2 {
    let angulo = lado as f32 * FRAC_PI_4;
    Vec2::new(angulo.cos() * RADIO.x, angulo.sin() * RADIO.y)
}

fn panel(lado: usize, profundidad: f32) -> Mat4 {
    let inicio = vertice(lado);
    let fin = vertice((lado + 1) % LADOS);
    let tramo = fin - inicio;
    Mat4::from_scale_rotation_translation(
        Vec3::new(tramo.length() + GROSOR, GROSOR, FONDO),
        Quat::from_rotation_z(tramo.to_angle()),
        inicio.midpoint(fin).extend(profundidad),
    )
}

#[cfg(test)]
mod pruebas {
    use super::{ENTRADA, LADOS, SEPARACION, Tunel};

    const CUADRO: f32 = 1.0 / 60.0;

    fn avanzar(tunel: &mut Tunel, segundos: f32) {
        for _ in 0..(segundos / CUADRO) as u32 {
            tunel.actualizar(95.0, CUADRO);
        }
    }

    #[test]
    fn abierto_se_llena_de_anillos_seguidos_y_cerrado_se_vacia() {
        let mut tunel = Tunel::default();
        avanzar(&mut tunel, 2.0);
        assert_eq!(tunel.luces().count(), 0);
        tunel.abrir();
        avanzar(&mut tunel, 8.0);
        let anillos = tunel.anillos.len();
        assert!(anillos > 30);
        for pareja in tunel.anillos.windows(2) {
            let distancia = pareja[0].profundidad - pareja[1].profundidad;
            assert!((distancia - SEPARACION).abs() < 0.01);
        }
        assert!(
            tunel
                .anillos
                .iter()
                .all(|anillo| anillo.profundidad >= ENTRADA)
        );
        assert_eq!(tunel.luces().count(), anillos * LADOS);
        let pares = tunel.paneles(true).count() + tunel.paneles(false).count();
        assert_eq!(pares, anillos * LADOS);
        tunel.cerrar();
        avanzar(&mut tunel, 8.0);
        assert_eq!(tunel.luces().count(), 0);
    }
}
