use std::f32::consts::PI;

use glam::{Mat4, Vec2, Vec3};

use super::amenazas::Blanco;
use super::proyectiles::Proyectiles;
use super::trampa::{Trampa, atrapa};
use crate::utilidades::Azar;

const SEGADORES_POR_OLEADA: usize = 5;
const FORMACIONES: [[Vec3; SEGADORES_POR_OLEADA]; 3] = [
    [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(-5.0, 2.0, -7.0),
        Vec3::new(5.0, 2.0, -7.0),
        Vec3::new(-10.0, 4.0, -14.0),
        Vec3::new(10.0, 4.0, -14.0),
    ],
    [
        Vec3::new(-12.0, 0.0, 0.0),
        Vec3::new(-6.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(12.0, 0.0, 0.0),
    ],
    [
        Vec3::new(-8.0, -6.0, 0.0),
        Vec3::new(-4.0, -3.0, -9.0),
        Vec3::new(0.0, 0.0, -18.0),
        Vec3::new(4.0, 3.0, -27.0),
        Vec3::new(8.0, 6.0, -36.0),
    ],
];
const PRIMERA_OLEADA: f32 = 2.5;
const OLEADAS_SIN_DISPAROS: u32 = 1;
const INTERVALO_DE_OLEADAS: f32 = 5.0;
const PROFUNDIDAD_DE_ENTRADA: f32 = -430.0;
const LIMITE_TRASERO: f32 = 18.0;
const FRACCION_DEL_AVANCE: f32 = 0.85;
const FRACCION_EN_COMBATE: f32 = 0.28;
const DISTANCIA_DE_COMBATE: f32 = -95.0;
const DISPERSION_DE_ENTRADA: Vec2 = Vec2::new(12.0, 7.0);
const ZONA_DE_VUELO: Vec2 = Vec2::new(28.0, 15.0);
const AMPLITUD_DEL_VAIVEN: Vec2 = Vec2::new(7.0, 2.5);
const RITMO_DEL_VAIVEN: Vec2 = Vec2::new(1.3, 0.9);
const ALABEO_DEL_VAIVEN: f32 = 0.6;
const TAMANIO: f32 = 4.4;
const RADIO_DE_CHOQUE: f32 = 2.0;
const GIRO_DEL_MODELO: f32 = 0.0;
const DISTANCIA_DE_TIRO_LEJANA: f32 = -260.0;
const DISTANCIA_DE_TIRO_CERCANA: f32 = -30.0;
const ESPERA_DE_TIRO_MINIMA: f32 = 1.8;
const ESPERA_DE_TIRO_MAXIMA: f32 = 3.6;
const VELOCIDAD_DEL_TIRO: f32 = 115.0;
const SEMILLA: u32 = 913;

struct Segador {
    ancla: Vec3,
    fase: f32,
    tiempo: f32,
    espera_de_tiro: f32,
    va_armado: bool,
}

pub struct Acoso<'a> {
    pub objetivo: Vec2,
    pub velocidad_de_avance: f32,
    pub disparos: &'a mut Proyectiles,
    pub hay_tregua: bool,
    pub trampa: Option<Trampa>,
}

pub struct Enjambre {
    segadores: Vec<Segador>,
    azar: Azar,
    espera_de_oleada: f32,
    oleadas_lanzadas: u32,
}

impl Enjambre {
    pub fn nuevo() -> Self {
        Self {
            segadores: Vec::new(),
            azar: Azar::nuevo(SEMILLA),
            espera_de_oleada: PRIMERA_OLEADA,
            oleadas_lanzadas: 0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, acoso: Acoso) {
        self.espera_de_oleada -= delta;
        if self.espera_de_oleada <= 0.0 && !acoso.hay_tregua {
            self.espera_de_oleada = INTERVALO_DE_OLEADAS;
            self.lanzar_oleada(acoso.objetivo);
        }
        let blanco = acoso.objetivo.extend(0.0);
        for segador in &mut self.segadores {
            if atrapa(acoso.trampa, segador.posicion()) {
                continue;
            }
            segador.tiempo += delta;
            segador.ancla.z += acoso.velocidad_de_avance * segador.fraccion_del_avance() * delta;
            segador.espera_de_tiro -= delta;
            if segador.puede_tirar() {
                segador.espera_de_tiro = self
                    .azar
                    .entre(ESPERA_DE_TIRO_MINIMA, ESPERA_DE_TIRO_MAXIMA);
                let origen = segador.posicion();
                let rumbo = (blanco - origen).normalize_or(Vec3::Z);
                acoso.disparos.lanzar(origen, rumbo * VELOCIDAD_DEL_TIRO);
            }
        }
        self.segadores
            .retain(|segador| segador.ancla.z <= LIMITE_TRASERO);
    }

    pub fn derribar_en(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let alcance = RADIO_DE_CHOQUE + radio;
        let indice = self
            .segadores
            .iter()
            .position(|segador| segador.posicion().distance_squared(punto) <= alcance * alcance)?;
        Some(self.segadores.swap_remove(indice).posicion())
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.segadores.iter().map(Segador::transformacion)
    }

    pub fn blancos(&self, avance: f32) -> impl Iterator<Item = Blanco> + '_ {
        self.segadores.iter().map(move |segador| Blanco {
            centro: segador.posicion(),
            velocidad: segador.velocidad(avance),
            radio: RADIO_DE_CHOQUE,
        })
    }

    fn lanzar_oleada(&mut self, objetivo: Vec2) {
        let desvio = Vec2::new(
            self.azar
                .entre(-DISPERSION_DE_ENTRADA.x, DISPERSION_DE_ENTRADA.x),
            self.azar
                .entre(-DISPERSION_DE_ENTRADA.y, DISPERSION_DE_ENTRADA.y),
        );
        let centro = (objetivo + desvio)
            .clamp(-ZONA_DE_VUELO, ZONA_DE_VUELO)
            .extend(PROFUNDIDAD_DE_ENTRADA);
        let formacion = FORMACIONES[self.azar.indice(FORMACIONES.len())];
        let fase = self.azar.entre(0.0, PI * 2.0);
        let va_armado = self.oleadas_lanzadas >= OLEADAS_SIN_DISPAROS;
        self.oleadas_lanzadas += 1;
        for puesto in formacion {
            let espera_de_tiro = self.azar.entre(0.0, ESPERA_DE_TIRO_MAXIMA);
            self.segadores.push(Segador {
                ancla: centro + puesto,
                fase,
                tiempo: 0.0,
                espera_de_tiro,
                va_armado,
            });
        }
    }
}

impl Segador {
    fn vaiven(&self) -> Vec2 {
        Vec2::new(
            (self.tiempo * RITMO_DEL_VAIVEN.x + self.fase).sin(),
            (self.tiempo * RITMO_DEL_VAIVEN.y + self.fase).cos(),
        )
    }

    fn posicion(&self) -> Vec3 {
        self.ancla + (self.vaiven() * AMPLITUD_DEL_VAIVEN).extend(0.0)
    }

    fn velocidad(&self, avance: f32) -> Vec3 {
        let ritmo = Vec2::new(
            (self.tiempo * RITMO_DEL_VAIVEN.x + self.fase).cos(),
            -(self.tiempo * RITMO_DEL_VAIVEN.y + self.fase).sin(),
        ) * RITMO_DEL_VAIVEN
            * AMPLITUD_DEL_VAIVEN;
        ritmo.extend(avance * self.fraccion_del_avance())
    }

    fn fraccion_del_avance(&self) -> f32 {
        if self.ancla.z > DISTANCIA_DE_COMBATE {
            FRACCION_EN_COMBATE
        } else {
            FRACCION_DEL_AVANCE
        }
    }

    fn puede_tirar(&self) -> bool {
        let esta_a_tiro =
            self.ancla.z > DISTANCIA_DE_TIRO_LEJANA && self.ancla.z < DISTANCIA_DE_TIRO_CERCANA;
        self.va_armado && esta_a_tiro && self.espera_de_tiro <= 0.0
    }

    fn transformacion(&self) -> Mat4 {
        let alabeo = (self.tiempo * RITMO_DEL_VAIVEN.x + self.fase).cos() * ALABEO_DEL_VAIVEN;
        Mat4::from_translation(self.posicion())
            * Mat4::from_rotation_z(-alabeo)
            * Mat4::from_rotation_y(GIRO_DEL_MODELO)
            * Mat4::from_scale(Vec3::splat(TAMANIO))
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Acoso, Enjambre, PRIMERA_OLEADA, SEGADORES_POR_OLEADA};
    use crate::juego::proyectiles::Proyectiles;
    use glam::{Vec2, Vec3};

    fn avanzar(enjambre: &mut Enjambre, disparos: &mut Proyectiles, segundos: f32) {
        let cuadros = (segundos * 60.0) as u32;
        for _ in 0..cuadros {
            let acoso = Acoso {
                objetivo: Vec2::ZERO,
                velocidad_de_avance: 70.0,
                disparos: &mut *disparos,
                hay_tregua: false,
                trampa: None,
            };
            enjambre.actualizar(1.0 / 60.0, acoso);
        }
    }

    #[test]
    fn la_primera_oleada_llega_completa_y_no_dispara_pero_la_segunda_si() {
        let mut enjambre = Enjambre::nuevo();
        let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
        avanzar(&mut enjambre, &mut disparos, PRIMERA_OLEADA + 0.1);
        assert_eq!(enjambre.transformaciones().count(), SEGADORES_POR_OLEADA);
        avanzar(&mut enjambre, &mut disparos, 4.5);
        assert_eq!(disparos.transformaciones().count(), 0);
        avanzar(&mut enjambre, &mut disparos, 10.0);
        assert!(disparos.transformaciones().count() > 0);
    }

    #[test]
    fn un_disparo_certero_derriba_un_segador() {
        let mut enjambre = Enjambre::nuevo();
        let mut disparos = Proyectiles::nuevos(0.3, 2.0, 60.0);
        avanzar(&mut enjambre, &mut disparos, PRIMERA_OLEADA + 0.1);
        let lugar = enjambre.segadores[0].posicion();
        assert!(enjambre.derribar_en(lugar, 0.2).is_some());
        assert_eq!(
            enjambre.transformaciones().count(),
            SEGADORES_POR_OLEADA - 1
        );
        assert!(enjambre.derribar_en(Vec3::Y * 900.0, 0.2).is_none());
    }
}
