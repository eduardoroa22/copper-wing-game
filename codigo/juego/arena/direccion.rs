use std::f32::consts::PI;

use glam::{Quat, Vec2, Vec3};

use super::cazadores::Cazadores;
use super::marco::{Marco, Traslado};
use super::pilotaje::{Gobierno, Orden, Pilotaje};
use super::polen::Polen;
use super::presa::Presa;
use super::prioridad::Prioridad;
use super::terreno::Terreno;
use super::vigias::Vigias;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;
use crate::utilidades::Azar;

const DISTANCIA_DE_ENTRADA: f32 = 250.0;
const TRAMO_SOBRE_EL_RIEL: f32 = 420.0;
const TRAMO_DEL_PUNTO_DE_CONTROL: f32 = 60.0;
const DISTANCIA_DE_LAS_OLEADAS: f32 = 390.0;
const ALTURA_DE_LAS_OLEADAS: f32 = 14.0;
const ESPERA_INICIAL: f32 = 1.0;
const ESPERA_ENTRE_OLEADAS: f32 = 3.0;
const REZAGADOS_ADMITIDOS: usize = 1;
const ISLAS_CON_VIGIA: [usize; 4] = [4, 7, 9, 12];
const DESCANSO_AL_DESPEJAR: f32 = 2.4;
const ALINEACION_MAXIMA: f32 = 10.0;
const ESPERA_PARA_PROBAR_LA_SALIDA: f32 = 4.0;
const DISTANCIA_DE_DESPEDIDA: f32 = 520.0;
const UMBRAL_DEL_CERCO: f32 = 0.2;
const SEMILLA: u32 = 7171;
const OLEADAS: [&[(usize, f32)]; 3] = [
    &[(5, 0.0)],
    &[(4, 0.4 * PI), (4, -0.4 * PI)],
    &[(4, PI), (5, 0.15 * PI)],
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fase {
    Aproximacion,
    Combate,
    Alineacion,
    Despedida,
    Riel,
}

pub struct PasoDeArena<'a> {
    pub delta: f32,
    pub posicion: Vec2,
    pub velocidad: f32,
    pub trampa: Option<Trampa>,
    pub disparos: &'a mut Proyectiles,
    pub hay_tregua: bool,
    pub sucesos: &'a mut Vec<Suceso>,
}

pub struct Arena {
    pub(super) pilotaje: Pilotaje,
    pub(super) terreno: Terreno,
    pub(super) cazadores: Cazadores,
    pub(super) vigias: Vigias,
    pub(super) polen: Polen,
    pub(super) prioridad: Prioridad,
    pub(super) velocidad: f32,
    pub(super) tiempo: f32,
    azar: Azar,
    fase: Fase,
    tiempo_en_fase: f32,
    oleada: usize,
    espera: f32,
    cerca_del_cerco: bool,
}

impl Arena {
    pub fn desde_el_riel() -> Self {
        Self::a_distancia(DISTANCIA_DE_ENTRADA + TRAMO_SOBRE_EL_RIEL)
    }

    pub fn en_la_entrada() -> Self {
        Self::a_distancia(DISTANCIA_DE_ENTRADA + TRAMO_DEL_PUNTO_DE_CONTROL)
    }

    pub fn ya_despejada() -> Self {
        Self {
            vigias: Vigias::default(),
            oleada: OLEADAS.len(),
            espera: ESPERA_PARA_PROBAR_LA_SALIDA,
            ..Self::en_la_entrada()
        }
    }

    fn a_distancia(distancia: f32) -> Self {
        let mut azar = Azar::nuevo(SEMILLA);
        let terreno = Terreno::sembrar(&mut azar);
        let mut vigias = Vigias::default();
        for (indice, suelo) in terreno.suelos_bajos().enumerate() {
            if ISLAS_CON_VIGIA.contains(&indice) {
                vigias.plantar(suelo, &mut azar);
            }
        }
        Self {
            pilotaje: Pilotaje::desde(Vec3::Z * distancia),
            terreno,
            cazadores: Cazadores::default(),
            vigias,
            polen: Polen::default(),
            prioridad: Prioridad::default(),
            velocidad: 0.0,
            tiempo: 0.0,
            azar,
            fase: Fase::Aproximacion,
            tiempo_en_fase: 0.0,
            oleada: 0,
            espera: ESPERA_INICIAL,
            cerca_del_cerco: false,
        }
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.polen.ajustar_densidad(densidad);
    }

    pub fn pilotar(&mut self, orden: &Orden) -> Traslado {
        let traslado = self.pilotaje.avanzar(orden);
        self.velocidad = orden.velocidad;
        self.polen.trasladar(&traslado);
        traslado
    }

    pub fn dar_la_vuelta(&mut self, sentido: f32) -> bool {
        self.pilotaje.dar_la_vuelta(sentido)
    }

    pub fn actualizar(&mut self, paso: PasoDeArena) -> bool {
        let PasoDeArena {
            delta,
            posicion,
            velocidad,
            trampa,
            disparos,
            hay_tregua,
            sucesos,
        } = paso;
        self.tiempo += delta;
        self.tiempo_en_fase += delta;
        self.terreno.actualizar(delta);
        let marco = *self.pilotaje.marco();
        let mut presa = Presa {
            marco: &marco,
            lugar: marco.al_mundo(posicion.extend(0.0)),
            velocidad: marco.rumbo() * velocidad,
            trampa,
            disparos,
            hay_tregua: hay_tregua || self.fase != Fase::Combate,
        };
        self.cazadores.actualizar(&mut presa, &mut self.azar, delta);
        self.vigias.actualizar(&mut presa, &mut self.azar, delta);
        let nave = presa.lugar;
        let candidatos: Vec<Vec3> = self.enemigos().collect();
        self.prioridad.actualizar(&candidatos, nave);
        self.vigilar_el_cerco(sucesos);
        if !matches!(self.fase, Fase::Aproximacion | Fase::Combate) {
            self.terreno.abrir_paso(nave, delta);
        }
        self.dirigir(delta, &marco, sucesos)
    }

    pub fn volvio_al_riel(&self) -> bool {
        self.fase == Fase::Riel
    }

    #[cfg(test)]
    pub fn fase(&self) -> Fase {
        self.fase
    }

    pub fn factor_de_avance(&self) -> f32 {
        self.pilotaje.factor_de_avance()
    }

    pub fn alabeo(&self) -> f32 {
        self.pilotaje.alabeo()
    }

    pub fn libertad(&self) -> f32 {
        self.pilotaje.libertad()
    }

    pub(super) fn enemigos(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.cazadores.lugares().chain(self.vigias.cabezas())
    }

    fn pasar_a(&mut self, fase: Fase) {
        self.fase = fase;
        self.tiempo_en_fase = 0.0;
        self.pilotaje.gobernar(match fase {
            Fase::Combate => Gobierno::Libre,
            Fase::Alineacion => Gobierno::Alinear,
            Fase::Aproximacion | Fase::Despedida | Fase::Riel => Gobierno::Recto,
        });
    }

    fn dirigir(&mut self, delta: f32, marco: &Marco, sucesos: &mut Vec<Suceso>) -> bool {
        match self.fase {
            Fase::Aproximacion if marco.lugar.z <= DISTANCIA_DE_ENTRADA => {
                self.pasar_a(Fase::Combate);
                sucesos.push(Suceso::ArenaAbierta);
            }
            Fase::Combate => self.combatir(delta, marco, sucesos),
            Fase::Alineacion
                if self.pilotaje.esta_alineado() || self.tiempo_en_fase >= ALINEACION_MAXIMA =>
            {
                self.pasar_a(Fase::Despedida);
            }
            Fase::Despedida if self.libertad() <= 0.0 => {
                self.pasar_a(Fase::Riel);
                sucesos.push(Suceso::ArenaCerrada);
            }
            Fase::Riel => return marco.lugar.z <= -DISTANCIA_DE_DESPEDIDA,
            _ => {}
        }
        false
    }

    fn combatir(&mut self, delta: f32, marco: &Marco, sucesos: &mut Vec<Suceso>) {
        self.espera -= delta;
        let quedan_oleadas = self.oleada < OLEADAS.len();
        if quedan_oleadas {
            if self.espera <= 0.0 && self.cazadores.cuantos() <= REZAGADOS_ADMITIDOS {
                self.lanzar_la_oleada(marco);
            }
            return;
        }
        if self.cazadores.cuantos() + self.vigias.cuantos() > 0 {
            self.espera = DESCANSO_AL_DESPEJAR;
        } else if self.espera <= 0.0 {
            self.pasar_a(Fase::Alineacion);
            sucesos.push(Suceso::ArenaDespejada);
        }
    }

    fn lanzar_la_oleada(&mut self, marco: &Marco) {
        for (cantidad, angulo) in OLEADAS[self.oleada] {
            let hacia = Quat::from_rotation_y(marco.guiniada + angulo) * Vec3::NEG_Z;
            let centro = marco.lugar
                + hacia * DISTANCIA_DE_LAS_OLEADAS
                + Vec3::Y * self.azar.entre(0.0, ALTURA_DE_LAS_OLEADAS);
            self.cazadores
                .soltar_escuadra(centro, marco.lugar, *cantidad, &mut self.azar);
        }
        self.oleada += 1;
        self.espera = ESPERA_ENTRE_OLEADAS;
    }

    fn vigilar_el_cerco(&mut self, sucesos: &mut Vec<Suceso>) {
        let cerca = self.pilotaje.fuerza_del_cerco() > UMBRAL_DEL_CERCO;
        if cerca && !self.cerca_del_cerco {
            sucesos.push(Suceso::PerimetroAvisa);
        }
        self.cerca_del_cerco = cerca;
    }
}
