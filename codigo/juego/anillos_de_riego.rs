use glam::{Mat4, Quat, Vec3};

const SEPARACION: f32 = 230.0;
const ENTRADA: f32 = -560.0;
const PRIMER_ANILLO: f32 = -150.0;
const LIMITE_TRASERO: f32 = 40.0;
const ALTURA_DEL_CENTRO: f32 = -4.0;
const VELOCIDAD_DE_GIRO: f32 = 0.12;

struct Anillo {
    profundidad: f32,
    giro: f32,
    sentido: f32,
}

#[derive(Default)]
pub struct AnillosDeRiego {
    anillos: Vec<Anillo>,
    colocados: u32,
}

impl AnillosDeRiego {
    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32, hay_campos: bool) {
        for anillo in &mut self.anillos {
            anillo.profundidad += velocidad_de_avance * delta;
            anillo.giro += anillo.sentido * VELOCIDAD_DE_GIRO * delta;
        }
        self.anillos
            .retain(|anillo| anillo.profundidad <= LIMITE_TRASERO);
        if !hay_campos {
            return;
        }
        if self.colocados == 0 {
            let mut profundidad = PRIMER_ANILLO;
            while profundidad > ENTRADA {
                self.colocar(profundidad);
                profundidad -= SEPARACION;
            }
        }
        let ultimo = self.anillos.last().map(|anillo| anillo.profundidad);
        if ultimo.is_none_or(|profundidad| profundidad >= ENTRADA + SEPARACION) {
            self.colocar(ultimo.map_or(ENTRADA, |profundidad| profundidad - SEPARACION));
        }
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.anillos.iter().map(|anillo| {
            let centro = Vec3::new(0.0, ALTURA_DEL_CENTRO, anillo.profundidad);
            Mat4::from_rotation_translation(Quat::from_rotation_z(anillo.giro), centro)
        })
    }

    fn colocar(&mut self, profundidad: f32) {
        let sentido = if self.colocados.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        self.anillos.push(Anillo {
            profundidad,
            giro: self.colocados as f32 * 0.4,
            sentido,
        });
        self.colocados += 1;
    }
}

#[cfg(test)]
mod pruebas {
    use super::{ALTURA_DEL_CENTRO, AnillosDeRiego, SEPARACION};
    use crate::juego::escenario::{GROSOR_DEL_ANILLO, RADIO_DEL_ANILLO};
    use glam::Vec2;

    const CUADRO: f32 = 1.0 / 60.0;

    fn avanzar(anillos: &mut AnillosDeRiego, segundos: f32, hay_campos: bool) {
        for _ in 0..(segundos / CUADRO) as u32 {
            anillos.actualizar(70.0, CUADRO, hay_campos);
        }
    }

    #[test]
    fn los_anillos_pasan_espaciados_solo_en_los_campos() {
        let mut anillos = AnillosDeRiego::default();
        avanzar(&mut anillos, 0.1, true);
        assert!(anillos.transformaciones().count() >= 2);
        avanzar(&mut anillos, 20.0, true);
        for pareja in anillos.anillos.windows(2) {
            let distancia = pareja[0].profundidad - pareja[1].profundidad;
            assert!((distancia - SEPARACION).abs() < 0.01);
        }
        avanzar(&mut anillos, 12.0, false);
        assert_eq!(anillos.transformaciones().count(), 0);
    }

    #[test]
    fn el_corredor_de_vuelo_cabe_dentro_del_anillo() {
        let esquina_de_la_camara = Vec2::new(34.0, 22.0);
        let centro = Vec2::new(0.0, ALTURA_DEL_CENTRO);
        let mas_lejos = (esquina_de_la_camara - centro)
            .length()
            .max((Vec2::new(34.0, -20.0) - centro).length());
        assert!(mas_lejos < RADIO_DEL_ANILLO - GROSOR_DEL_ANILLO * 2.0 - 10.0);
    }
}
