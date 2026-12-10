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

pub struct Amenazas {
    enjambre: Enjambre,
    jefe: Option<Trillador>,
    cosechadora: Cosechadora,
    cultivos: Cultivos,
    fumigadores: Fumigadores,
    hay_siembra: bool,
    hay_fumigadores: bool,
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

    pub fn actualizar(&mut self, delta: f32, mut acoso: Acoso, sucesos: &mut Vec<Suceso>) {
        let objetivo = acoso.objetivo;
        let trampa = acoso.trampa;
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
        self.fumigadores
            .actualizar(delta, acoso.velocidad_de_avance, llegan_fumigadores, trampa);
        acoso.hay_tregua =
            acoso.hay_tregua || self.jefe.is_some() || self.cosechadora_pide_tregua();
        self.enjambre.actualizar(delta, acoso);
        if let Some(jefe) = &mut self.jefe {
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
        self.cultivos.balizas()
    }

    #[cfg(test)]
    pub fn fumigadores(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.fumigadores.posiciones()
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
        !matches!(self.cosechadora.etapa(), Etapa::Lejana | Etapa::Compuertas)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Amenazas;
    use crate::juego::enjambre::Acoso;
    use crate::juego::proyectiles::Proyectiles;
    use crate::juego::sucesos::Suceso;
    use glam::{Vec2, Vec3};

    fn avanzar(amenazas: &mut Amenazas, segundos: f32) -> Vec<Suceso> {
        let mut disparos = Proyectiles::nuevos(0.3, 2.0, 5.0);
        let mut sucesos = Vec::new();
        for _ in 0..(segundos * 60.0) as u32 {
            let acoso = Acoso {
                objetivo: Vec2::ZERO,
                velocidad_de_avance: 70.0,
                disparos: &mut disparos,
                hay_tregua: false,
                trampa: None,
            };
            amenazas.actualizar(1.0 / 60.0, acoso, &mut sucesos);
        }
        sucesos
    }

    #[test]
    fn sin_ordenes_no_aparece_ningun_jefe() {
        let mut amenazas = Amenazas::nuevas();
        let sucesos = avanzar(&mut amenazas, 120.0);
        assert!(!sucesos.contains(&Suceso::JefeAparece));
        assert!(!sucesos.contains(&Suceso::CosechadoraLlega));
        assert_eq!(amenazas.vida_del_jefe(), 0.0);
    }

    #[test]
    fn el_trillador_convocado_embiste_y_cae_a_disparos() {
        let mut amenazas = Amenazas::nuevas();
        let mut sucesos = Vec::new();
        amenazas.convocar_trillador(Vec2::ZERO, &mut sucesos);
        amenazas.convocar_trillador(Vec2::ZERO, &mut sucesos);
        assert_eq!(sucesos, vec![Suceso::JefeAparece]);
        assert!(avanzar(&mut amenazas, 8.0).contains(&Suceso::JefeEmbiste));
        let mut ultimo = None;
        while let Some(jefe) = amenazas.jefe.as_ref() {
            let lugar = jefe.posicion();
            ultimo = amenazas.recibir_disparo(lugar, 0.5).map(|baja| baja.suceso);
        }
        assert_eq!(ultimo, Some(Suceso::JefeDerribado));
        assert_eq!(amenazas.jefes().count(), 0);
    }

    #[test]
    fn la_cosechadora_convocada_llega_con_sus_puntos_debiles() {
        let mut amenazas = Amenazas::nuevas();
        let mut sucesos = Vec::new();
        amenazas.convocar_cosechadora(&mut sucesos);
        assert_eq!(sucesos, vec![Suceso::CosechadoraLlega]);
        avanzar(&mut amenazas, 6.0);
        assert_eq!(amenazas.vida_del_jefe(), 1.0);
        assert_eq!(amenazas.seniales_de_puntos_debiles().count(), 2);
        assert!(amenazas.recibir_disparo(Vec3::Y * 900.0, 0.5).is_none());
    }
}
