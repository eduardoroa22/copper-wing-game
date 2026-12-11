use glam::{Mat4, Vec2, Vec3};

use super::cosechadora::{Cosechadora, Etapa};
use super::cultivos::{Cultivos, Siembra};
use super::enjambre::{Acoso, Enjambre};
use super::fumigadores::Fumigadores;
use super::piezas::Piezas;
use super::sucesos::Suceso;
use super::trampa::atrapa;
use super::trillador::Trillador;
use crate::motor::Resplandor;

const VIDA_DEL_TRILLADOR: u32 = 95;
const GROSOR_DE_LA_SENIAL: f32 = 0.5;
const TAMANIO_DE_LA_SENIAL: f32 = 0.55;
const GIRO_DE_LA_SENIAL: f32 = 2.5;

pub struct Baja {
    pub lugar: Vec3,
    pub suceso: Suceso,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Blanco {
    pub centro: Vec3,
    pub velocidad: Vec3,
    pub radio: f32,
}

pub struct Amenazas {
    enjambre: Enjambre,
    jefe: Option<Trillador>,
    cosechadora: Cosechadora,
    cultivos: Cultivos,
    fumigadores: Fumigadores,
    hay_siembra: bool,
    hay_fumigadores: bool,
    avance: f32,
}

impl Amenazas {
    pub fn nuevas() -> Self {
        Self {
            enjambre: Enjambre::nuevo(),
            jefe: None,
            cosechadora: Cosechadora::nueva(),
            cultivos: Cultivos::nuevos(),
            fumigadores: Fumigadores::nuevos(),
            hay_siembra: false,
            hay_fumigadores: false,
            avance: 0.0,
        }
    }

    pub fn disponer(&mut self, hay_siembra: bool, hay_fumigadores: bool) {
        self.hay_siembra = hay_siembra;
        self.hay_fumigadores = hay_fumigadores;
    }

    pub fn convocar_trillador(&mut self, objetivo: Vec2, sucesos: &mut Vec<Suceso>) {
        if self.jefe.is_none() {
            self.jefe = Some(Trillador::nuevo(VIDA_DEL_TRILLADOR, objetivo));
            sucesos.push(Suceso::JefeAparece);
        }
    }

    pub fn convocar_cosechadora(&mut self, sucesos: &mut Vec<Suceso>) {
        if self.cosechadora.etapa() == Etapa::Lejana {
            self.cosechadora.convocar(0);
            sucesos.push(Suceso::CosechadoraLlega);
        }
    }

    pub fn abrir_la_boca(&mut self) {
        self.cosechadora.convocar(0);
        self.cosechadora.abrir_la_boca();
    }

    pub fn tragar_a_cobre(&mut self) {
        self.enjambre = Enjambre::nuevo();
        self.fumigadores = Fumigadores::nuevos();
        self.cosechadora.tragar();
    }

    pub fn retirar_la_cosechadora(&mut self) {
        self.cosechadora.retirarse();
    }

    pub fn etapa_de_la_cosechadora(&self) -> Etapa {
        self.cosechadora.etapa()
    }

    pub fn actualizar(&mut self, delta: f32, mut acoso: Acoso, sucesos: &mut Vec<Suceso>) {
        let objetivo = acoso.objetivo;
        let trampa = acoso.trampa;
        self.avance = acoso.velocidad_de_avance;
        self.cosechadora
            .actualizar(delta, objetivo, &mut *acoso.disparos);
        let siembra = Siembra {
            velocidad_de_avance: acoso.velocidad_de_avance,
            hay_siembra: self.hay_siembra,
            estan_armados: !acoso.hay_tregua,
            objetivo,
            disparos: &mut *acoso.disparos,
            trampa,
        };
        self.cultivos.actualizar(delta, siembra);
        let llegan_fumigadores = self.hay_fumigadores && self.jefe.is_none();
        self.fumigadores.actualizar(
            delta,
            acoso.velocidad_de_avance,
            llegan_fumigadores,
            trampa,
            sucesos,
        );
        acoso.hay_tregua =
            acoso.hay_tregua || self.jefe.is_some() || self.cosechadora_pide_tregua();
        self.enjambre.actualizar(delta, acoso);
        if let Some(jefe) = &mut self.jefe {
            jefe.apagar_destello(delta);
            let esta_atrapado = atrapa(trampa, jefe.posicion());
            if !esta_atrapado && jefe.actualizar(delta, objetivo) {
                sucesos.push(Suceso::JefeEmbiste);
            }
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if let Some(lugar) = self.enjambre.derribar_en(punto, radio) {
            return Some(Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
            });
        }
        let impacto_en_el_jefe = self
            .jefe
            .as_mut()
            .and_then(|jefe| jefe.recibir_disparo(punto, radio));
        if let Some(impacto) = impacto_en_el_jefe {
            let suceso = if impacto.fue_destruido {
                self.jefe = None;
                Suceso::JefeDerribado
            } else {
                Suceso::ImpactoEnJefe
            };
            return Some(Baja {
                lugar: impacto.lugar,
                suceso,
            });
        }
        self.cultivos
            .recibir_disparo(punto, radio)
            .or_else(|| self.fumigadores.recibir_disparo(punto, radio))
            .or_else(|| self.cosechadora.recibir_disparo(punto, radio))
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        if let Some(segador) = self.enjambre.derribar_en(lugar, radio) {
            return Some(segador);
        }
        let jefe = self
            .jefe
            .as_ref()
            .filter(|jefe| jefe.toca(lugar, radio))
            .map(Trillador::posicion);
        jefe.or_else(|| self.cultivos.choca_con(lugar, radio))
            .or_else(|| self.fumigadores.choca_con(lugar, radio))
    }

    pub fn humo(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.fumigadores.humo()
    }

    pub fn piezas(&self) -> Piezas {
        let mut piezas = Piezas::new();
        self.cultivos.agregar_piezas(&mut piezas);
        self.fumigadores.agregar_piezas(&mut piezas);
        piezas
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.cultivos.balizas().chain(self.fumigadores.balizas())
    }

    pub fn resplandores_de_la_cosechadora(&self, centro_de_camara: Vec2) -> Vec<Resplandor> {
        self.cosechadora.resplandores(centro_de_camara)
    }

    pub fn blancos(&self) -> Vec<Blanco> {
        let avance = self.avance;
        let quieto = Vec3::ZERO;
        let jefe = self.jefe.iter().map(|jefe| Blanco {
            centro: jefe.posicion(),
            velocidad: quieto,
            radio: jefe.radio(),
        });
        let debiles = self
            .cosechadora
            .puntos_debiles()
            .into_iter()
            .map(|debil| Blanco {
                centro: debil.lugar,
                velocidad: quieto,
                radio: debil.radio,
            });
        self.enjambre
            .blancos(avance)
            .chain(jefe)
            .chain(self.cultivos.blancos(avance))
            .chain(self.fumigadores.blancos())
            .chain(debiles)
            .collect()
    }

    #[cfg(test)]
    pub fn fumigadores(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fumigadores.posiciones()
    }

    #[cfg(test)]
    pub fn trillador(&self) -> Option<Vec3> {
        self.jefe.as_ref().map(Trillador::posicion)
    }

    #[cfg(test)]
    pub fn espantapajaros(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.cultivos.cabezas()
    }

    pub fn vida_del_jefe(&self) -> f32 {
        self.jefe
            .as_ref()
            .map_or(self.cosechadora.vida_restante(), Trillador::vida_restante)
    }

    pub fn aviso_de_fumigador(&self) -> Option<(f32, f32)> {
        self.fumigadores.aviso()
    }

    pub fn destello_del_jefe(&self) -> f32 {
        self.jefe.as_ref().map_or(0.0, Trillador::destello)
    }

    pub fn hay_trillador(&self) -> bool {
        self.jefe.is_some()
    }

    pub fn segadores(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.enjambre.transformaciones()
    }

    pub fn jefes(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.jefe.iter().map(Trillador::transformacion)
    }

    pub fn cosechadora(&self, centro_de_camara: Vec2) -> Mat4 {
        self.cosechadora.transformacion(centro_de_camara)
    }

    pub fn lejania_de_la_cosechadora(&self) -> f32 {
        self.cosechadora.lejania()
    }

    pub fn seniales_de_puntos_debiles(&self) -> impl Iterator<Item = Mat4> {
        let giro = self.cosechadora.tiempo_en_etapa() * GIRO_DE_LA_SENIAL;
        self.cosechadora
            .puntos_debiles()
            .into_iter()
            .map(move |debil| {
                let lado = debil.radio * TAMANIO_DE_LA_SENIAL * (1.0 + 0.15 * (giro * 2.0).sin());
                Mat4::from_translation(debil.lugar + Vec3::Z * 2.0)
                    * Mat4::from_rotation_z(giro)
                    * Mat4::from_scale(Vec3::new(lado, lado, GROSOR_DE_LA_SENIAL))
            })
    }

    fn cosechadora_pide_tregua(&self) -> bool {
        !matches!(
            self.cosechadora.etapa(),
            Etapa::Lejana | Etapa::Compuertas | Etapa::Interior
        )
    }
}
