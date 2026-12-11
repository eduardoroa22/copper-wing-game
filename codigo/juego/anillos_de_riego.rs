use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec2, Vec3};

use super::escenario::{GROSOR_DEL_ANILLO, RADIO_DEL_ANILLO};
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const SEPARACION: f32 = 230.0;
const ENTRADA: f32 = -560.0;
const PRIMER_ANILLO: f32 = -150.0;
const LIMITE_TRASERO: f32 = 40.0;
const ALTURA_DEL_CENTRO: f32 = -4.0;
const VELOCIDAD_DE_GIRO: f32 = 0.12;
const RADIO_DEL_CHORRO: f32 = 12.0;
const LATERAL_DEL_CHORRO: f32 = 22.0;
const ALTURA_DEL_CHORRO: f32 = 12.0;
const SALTO_MAXIMO_DEL_CHORRO: f32 = 30.0;
const SEMILLA_DEL_CHORRO: u32 = 2209;
const TRAMOS_DEL_CHORRO: usize = 10;
const RADIO_INICIAL_DEL_CHORRO: f32 = 0.9;
const RADIO_FINAL_DEL_CHORRO: f32 = 2.2;
const COLOR_DEL_AGUA: [f32; 4] = [0.55, 0.86, 1.0, 1.0];
const COBERTURA_DEL_CHORRO: f32 = 0.5;
const BOCANADAS_DE_BRUMA: usize = 6;
const RADIO_DE_LA_BRUMA: f32 = 5.0;
const SEPARACION_DE_LA_BRUMA: f32 = 7.0;
const COBERTURA_DE_LA_BRUMA: f32 = 0.35;

struct Anillo {
    profundidad: f32,
    giro: f32,
    sentido: f32,
    chorro: Option<Vec2>,
}

pub struct AnillosDeRiego {
    anillos: Vec<Anillo>,
    colocados: u32,
    azar: Azar,
    ultimo_chorro: Option<Vec2>,
}

impl Default for AnillosDeRiego {
    fn default() -> Self {
        Self {
            anillos: Vec::new(),
            colocados: 0,
            azar: Azar::nuevo(SEMILLA_DEL_CHORRO),
            ultimo_chorro: None,
        }
    }
}

impl AnillosDeRiego {
    pub fn actualizar(
        &mut self,
        velocidad_de_avance: f32,
        delta: f32,
        hay_campos: bool,
        nave: Vec2,
    ) -> bool {
        let mut cruzo_un_chorro = false;
        for anillo in &mut self.anillos {
            let antes = anillo.profundidad;
            anillo.profundidad += velocidad_de_avance * delta;
            anillo.giro += anillo.sentido * VELOCIDAD_DE_GIRO * delta;
            let lo_cruza = antes < 0.0 && anillo.profundidad >= 0.0;
            let dentro = anillo
                .chorro
                .is_some_and(|chorro| chorro.distance(nave) <= RADIO_DEL_CHORRO);
            cruzo_un_chorro |= lo_cruza && dentro;
        }
        self.anillos
            .retain(|anillo| anillo.profundidad <= LIMITE_TRASERO);
        if hay_campos {
            self.reponer();
        }
        cruzo_un_chorro
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.anillos.iter().map(|anillo| {
            let centro = Vec3::new(0.0, ALTURA_DEL_CENTRO, anillo.profundidad);
            Mat4::from_rotation_translation(Quat::from_rotation_z(anillo.giro), centro)
        })
    }

    pub fn chorros(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.anillos.iter().flat_map(|anillo| {
            let resplandores = anillo
                .chorro
                .map(|chorro| resplandores_del_chorro(chorro, anillo.profundidad));
            resplandores.into_iter().flatten()
        })
    }

    fn reponer(&mut self) {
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

    fn colocar(&mut self, profundidad: f32) {
        let es_par = self.colocados.is_multiple_of(2);
        let chorro = (!es_par).then(|| self.elegir_chorro());
        self.anillos.push(Anillo {
            profundidad,
            giro: self.colocados as f32 * 0.4,
            sentido: if es_par { 1.0 } else { -1.0 },
            chorro,
        });
        self.colocados += 1;
    }

    fn elegir_chorro(&mut self) -> Vec2 {
        let deseado = Vec2::new(
            self.azar.entre(-LATERAL_DEL_CHORRO, LATERAL_DEL_CHORRO),
            ALTURA_DEL_CENTRO + self.azar.entre(-ALTURA_DEL_CHORRO, ALTURA_DEL_CHORRO),
        );
        let chorro = match self.ultimo_chorro {
            Some(anterior) => {
                anterior + (deseado - anterior).clamp_length_max(SALTO_MAXIMO_DEL_CHORRO)
            }
            None => deseado,
        };
        self.ultimo_chorro = Some(chorro);
        chorro
    }
}

fn resplandores_del_chorro(chorro: Vec2, profundidad: f32) -> Vec<Resplandor> {
    let centro_del_anillo = Vec2::new(0.0, ALTURA_DEL_CENTRO);
    let rumbo = (chorro - centro_del_anillo).normalize_or(Vec2::Y);
    let boquilla = centro_del_anillo + rumbo * (RADIO_DEL_ANILLO - GROSOR_DEL_ANILLO);
    let tramo = (chorro - boquilla) / TRAMOS_DEL_CHORRO as f32;
    let agua = (0..TRAMOS_DEL_CHORRO).map(|indice| {
        let avance = (indice as f32 + 0.5) / TRAMOS_DEL_CHORRO as f32;
        let centro = boquilla + tramo * (indice as f32 + 0.5);
        let radio =
            RADIO_INICIAL_DEL_CHORRO + (RADIO_FINAL_DEL_CHORRO - RADIO_INICIAL_DEL_CHORRO) * avance;
        Resplandor::redondo(centro.extend(profundidad), radio, COLOR_DEL_AGUA)
            .alargado((tramo * 0.5).extend(0.0))
            .atenuado(COBERTURA_DEL_CHORRO)
    });
    let bruma = (0..BOCANADAS_DE_BRUMA).map(|indice| {
        let angulo = indice as f32 / BOCANADAS_DE_BRUMA as f32 * TAU;
        let lugar = chorro + Vec2::from_angle(angulo) * SEPARACION_DE_LA_BRUMA;
        Resplandor::redondo(lugar.extend(profundidad), RADIO_DE_LA_BRUMA, COLOR_DEL_AGUA)
            .atenuado(COBERTURA_DE_LA_BRUMA)
    });
    agua.chain(bruma).collect()
}

#[cfg(test)]
mod pruebas {
    use super::{ALTURA_DEL_CENTRO, AnillosDeRiego, RADIO_DEL_CHORRO, SEPARACION};
    use crate::juego::escenario::{GROSOR_DEL_ANILLO, RADIO_DEL_ANILLO};
    use glam::Vec2;

    const CUADRO: f32 = 1.0 / 60.0;

    fn avanzar(anillos: &mut AnillosDeRiego, segundos: f32, hay_campos: bool, nave: Vec2) -> u32 {
        let mut cruces = 0;
        for _ in 0..(segundos / CUADRO) as u32 {
            cruces += u32::from(anillos.actualizar(70.0, CUADRO, hay_campos, nave));
        }
        cruces
    }

    #[test]
    fn los_anillos_pasan_espaciados_solo_en_los_campos() {
        let mut anillos = AnillosDeRiego::default();
        avanzar(&mut anillos, 0.1, true, Vec2::ZERO);
        assert!(anillos.transformaciones().count() >= 2);
        avanzar(&mut anillos, 20.0, true, Vec2::ZERO);
        for pareja in anillos.anillos.windows(2) {
            let distancia = pareja[0].profundidad - pareja[1].profundidad;
            assert!((distancia - SEPARACION).abs() < 0.01);
        }
        avanzar(&mut anillos, 12.0, false, Vec2::ZERO);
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

    #[test]
    fn el_chorro_cabe_en_el_corredor() {
        let mut anillos = AnillosDeRiego::default();
        let chorros: Vec<Vec2> = (0..50).map(|_| anillos.elegir_chorro()).collect();
        for chorro in &chorros {
            assert!(chorro.x.abs() + RADIO_DEL_CHORRO <= 34.0 + 6.0);
            assert!((chorro.y - ALTURA_DEL_CENTRO).abs() + RADIO_DEL_CHORRO <= 20.0 + 6.0);
        }
        for pareja in chorros.windows(2) {
            assert!(pareja[0].distance(pareja[1]) <= 30.0 + 0.001);
        }
    }

    #[test]
    fn solo_refresca_quien_cruza_por_el_chorro() {
        let mut dentro = AnillosDeRiego::default();
        avanzar(&mut dentro, 0.1, true, Vec2::ZERO);
        let chorro = dentro.anillos.iter().find_map(|anillo| anillo.chorro);
        let chorro = chorro.unwrap_or_default();
        assert!(dentro.chorros().count() >= 16);
        let mut fuera = AnillosDeRiego::default();
        let lejos = chorro + Vec2::new(0.0, RADIO_DEL_CHORRO + 2.0);
        assert_eq!(avanzar(&mut fuera, 6.0, true, lejos), 0);
        assert_eq!(avanzar(&mut dentro, 6.0, true, chorro), 1);
    }
}
