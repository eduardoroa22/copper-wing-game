use glam::{Vec2, Vec3};

use super::acorazadas::Acorazadas;
use super::acosadoras::Acosadoras;
use super::cazadores::Cazadores;
use super::marco::Marco;
use super::nodriza::{CENTRO_DEL_CERCO, Nodriza, RADIO_DEL_ASEDIO, esta_dentro_del_casco};
use super::oleadas::Turno;
use super::pilotaje::{Gobierno, Pilotaje};
use super::polen::Polen;
use super::presa::Presa;
use super::prioridad::Prioridad;
use super::solidos::Contacto;
use super::terreno::Terreno;
use super::trillador::Trillador;
use super::vigias::Vigias;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;
use crate::utilidades::Azar;

const DISTANCIA_DE_ENTRADA: f32 = 250.0;
const TRAMO_SOBRE_EL_RIEL: f32 = 620.0;
const TRAMO_DEL_PUNTO_DE_CONTROL: f32 = 60.0;
const ESPERA_INICIAL: f32 = 1.0;
const ISLAS_CON_VIGIA: [usize; 4] = [4, 7, 9, 12];
const ALINEACION_MAXIMA: f32 = 10.0;
const ESPERA_PARA_PROBAR_LA_SALIDA: f32 = 4.0;
const DISTANCIA_DE_DESPEDIDA: f32 = 520.0;
const UMBRAL_DEL_CERCO: f32 = 0.2;
const MARGEN_DE_LA_NODRIZA: f32 = 70.0;
const SEMILLA: u32 = 7171;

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
    pub hace_sacacorchos: bool,
    pub sucesos: &'a mut Vec<Suceso>,
}

pub struct Arena {
    pub(super) pilotaje: Pilotaje,
    pub(super) terreno: Terreno,
    pub(super) cazadores: Cazadores,
    pub(super) vigias: Vigias,
    pub(super) acosadoras: Acosadoras,
    pub(super) acorazadas: Acorazadas,
    pub(super) polen: Polen,
    pub(super) prioridad: Prioridad,
    pub(super) velocidad: f32,
    pub(super) tiempo: f32,
    pub(super) jefe: Option<Trillador>,
    pub(super) nodriza: Option<Nodriza>,
    pub(super) azar: Azar,
    pub(super) turno: Turno,
    pub(super) espera: f32,
    fase: Fase,
    tiempo_en_fase: f32,
    cerca_del_cerco: bool,
    pub(super) densidad: f32,
    pub(super) contacto: Contacto,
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
            turno: Turno::Despejado,
            espera: ESPERA_PARA_PROBAR_LA_SALIDA,
            ..Self::en_la_entrada()
        }
    }

    pub fn ante_el_trillador() -> Self {
        Self {
            turno: Turno::Oleada(usize::MAX),
            ..Self::en_la_entrada()
        }
    }

    pub(super) fn con_nodriza(nodriza: Nodriza) -> Self {
        let abierta = nodriza.abrio_la_boca();
        let mut arena = Self {
            vigias: Vigias::default(),
            turno: Turno::Asedio,
            nodriza: Some(nodriza),
            ..Self::en_la_entrada()
        };
        arena
            .terreno
            .despejar(|lugar| esta_dentro_del_casco(lugar, MARGEN_DE_LA_NODRIZA));
        arena.pilotaje.acotar(CENTRO_DEL_CERCO, RADIO_DEL_ASEDIO);
        if abierta {
            arena.pasar_a(Fase::Combate);
        }
        arena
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
            acosadoras: Acosadoras::default(),
            acorazadas: Acorazadas::default(),
            polen: Polen::default(),
            prioridad: Prioridad::default(),
            velocidad: 0.0,
            tiempo: 0.0,
            jefe: None,
            nodriza: None,
            azar,
            turno: Turno::Oleada(0),
            fase: Fase::Aproximacion,
            tiempo_en_fase: 0.0,
            espera: ESPERA_INICIAL,
            cerca_del_cerco: false,
            densidad: 1.0,
            contacto: Contacto::default(),
        }
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.polen.ajustar_densidad(densidad);
        self.densidad = densidad;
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
            hace_sacacorchos,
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
            hace_sacacorchos,
        };
        self.cazadores.actualizar(&mut presa, &mut self.azar, delta);
        self.acosadoras.actualizar(&mut presa, delta, sucesos);
        self.acorazadas.actualizar(&mut presa, delta);
        self.apartar_a_los_cazadores();
        self.vigias.actualizar(&mut presa, &mut self.azar, delta);
        if let Some(jefe) = &mut self.jefe {
            jefe.actualizar(&mut presa, delta, sucesos);
        }
        self.asediar(&mut presa, delta, sucesos);
        let nave = presa.lugar;
        let candidatos: Vec<Vec3> = match &self.jefe {
            Some(jefe) => vec![jefe.blanco().0],
            None => self.enemigos().collect(),
        };
        self.prioridad.actualizar(&candidatos, nave);
        self.vigilar_el_cerco(sucesos);
        if !matches!(self.fase, Fase::Aproximacion | Fase::Combate) {
            self.terreno.abrir_paso(nave, delta);
        }
        self.dirigir(delta, &marco, sucesos)
    }

    pub fn llego_el_jefe(&self) -> bool {
        matches!(self.turno, Turno::Jefe | Turno::Despejado)
    }

    pub fn viene_por_el_riel(&self) -> bool {
        self.fase == Fase::Aproximacion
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
        let debiles = self.nodriza.iter().flat_map(Nodriza::puntos_debiles);
        self.cazadores
            .lugares()
            .chain(self.vigias.cabezas())
            .chain(self.flotilla().map(|(lugar, _, _)| lugar))
            .chain(debiles.map(|debil| debil.lugar))
    }

    pub(super) fn pasar_a(&mut self, fase: Fase) {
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
            Fase::Combate if self.nodriza.is_some() => self.dirigir_el_asedio(sucesos),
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
            Fase::Riel => {
                return self.nodriza.is_none() && marco.lugar.z <= -DISTANCIA_DE_DESPEDIDA;
            }
            _ => {}
        }
        false
    }

    fn vigilar_el_cerco(&mut self, sucesos: &mut Vec<Suceso>) {
        let cerca = self.pilotaje.fuerza_del_cerco() > UMBRAL_DEL_CERCO;
        if cerca && !self.cerca_del_cerco {
            sucesos.push(Suceso::PerimetroAvisa);
        }
        self.cerca_del_cerco = cerca;
    }
}
