use glam::{Mat4, Vec2, Vec3};

use super::cosechadora::{Cosechadora, Etapa};
use super::enjambre::{Acoso, Enjambre};
use super::sucesos::Suceso;
use super::trampa::atrapa;
use super::trillador::Trillador;

const ESPERA_DEL_PRIMER_JEFE: f32 = 28.0;
const ESPERA_ENTRE_JEFES: f32 = 40.0;
const ESPERA_DE_LA_COSECHADORA: f32 = 12.0;
const VIDA_DEL_PRIMER_JEFE: u32 = 95;
const VIDA_EXTRA_POR_DERROTA: u32 = 15;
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
    espera_del_jefe: f32,
    espera_de_la_cosechadora: Option<f32>,
    jefes_derrotados: u32,
    cosechadoras_vencidas: u32,
}

impl Amenazas {
    pub fn nuevas() -> Self {
        Self {
            enjambre: Enjambre::nuevo(),
            jefe: None,
            cosechadora: Cosechadora::nueva(),
            espera_del_jefe: ESPERA_DEL_PRIMER_JEFE,
            espera_de_la_cosechadora: None,
            jefes_derrotados: 0,
            cosechadoras_vencidas: 0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, mut acoso: Acoso, sucesos: &mut Vec<Suceso>) {
        let objetivo = acoso.objetivo;
        let trampa = acoso.trampa;
        self.cosechadora
            .actualizar(delta, objetivo, &mut *acoso.disparos);
        acoso.hay_tregua = self.jefe.is_some() || self.cosechadora_pide_tregua();
        self.enjambre.actualizar(delta, acoso);
        if let Some(jefe) = &mut self.jefe {
            let esta_atrapado = atrapa(trampa, jefe.posicion());
            if !esta_atrapado && jefe.actualizar(delta, objetivo) {
                sucesos.push(Suceso::JefeEmbiste);
            }
        } else if let Some(espera) = &mut self.espera_de_la_cosechadora {
            *espera -= delta;
            if *espera <= 0.0 {
                self.espera_de_la_cosechadora = None;
                self.cosechadora.convocar(self.cosechadoras_vencidas);
                sucesos.push(Suceso::CosechadoraLlega);
            }
        } else if self.cosechadora.etapa() == Etapa::Lejana {
            self.esperar_al_trillador(delta, objetivo, sucesos);
        }
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if let Some(lugar) = self.enjambre.derribar_en(punto, radio) {
            return Some(Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
            });
        }
        if let Some(jefe) = &mut self.jefe {
            let impacto = jefe.recibir_disparo(punto, radio)?;
            let suceso = if impacto.fue_destruido {
                self.jefe = None;
                self.jefes_derrotados += 1;
                self.espera_de_la_cosechadora = Some(ESPERA_DE_LA_COSECHADORA);
                Suceso::JefeDerribado
            } else {
                Suceso::ImpactoEnJefe
            };
            return Some(Baja {
                lugar: impacto.lugar,
                suceso,
            });
        }
        let baja = self.cosechadora.recibir_disparo(punto, radio)?;
        if baja.suceso == Suceso::CosechadoraVencida {
            self.cosechadoras_vencidas += 1;
            self.espera_del_jefe = ESPERA_ENTRE_JEFES;
        }
        Some(baja)
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        if let Some(segador) = self.enjambre.derribar_en(lugar, radio) {
            return Some(segador);
        }
        let jefe = self.jefe.as_ref()?;
        jefe.toca(lugar, radio).then(|| jefe.posicion())
    }

    pub fn vida_del_jefe(&self) -> f32 {
        self.jefe
            .as_ref()
            .map_or(self.cosechadora.vida_restante(), Trillador::vida_restante)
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

    fn esperar_al_trillador(&mut self, delta: f32, objetivo: Vec2, sucesos: &mut Vec<Suceso>) {
        self.espera_del_jefe -= delta;
        if self.espera_del_jefe <= 0.0 {
            let vida = VIDA_DEL_PRIMER_JEFE + VIDA_EXTRA_POR_DERROTA * self.jefes_derrotados;
            self.jefe = Some(Trillador::nuevo(vida, objetivo));
            sucesos.push(Suceso::JefeAparece);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Amenazas, ESPERA_DE_LA_COSECHADORA, ESPERA_DEL_PRIMER_JEFE};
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

    fn derribar_al_trillador(amenazas: &mut Amenazas) -> Option<Suceso> {
        let lugar = amenazas.jefe.as_ref().map(|jefe| jefe.posicion());
        let lugar = lugar.unwrap_or(Vec3::ZERO);
        let mut ultimo = None;
        while amenazas.jefe.is_some() {
            ultimo = amenazas.recibir_disparo(lugar, 0.5).map(|baja| baja.suceso);
        }
        ultimo
    }

    #[test]
    fn el_jefe_aparece_a_su_hora_y_embiste() {
        let mut amenazas = Amenazas::nuevas();
        let antes = avanzar(&mut amenazas, ESPERA_DEL_PRIMER_JEFE - 1.0);
        assert!(!antes.contains(&Suceso::JefeAparece));
        assert_eq!(amenazas.vida_del_jefe(), 0.0);
        let despues = avanzar(&mut amenazas, 8.0);
        assert!(despues.contains(&Suceso::JefeAparece));
        assert!(despues.contains(&Suceso::JefeEmbiste));
        assert_eq!(amenazas.vida_del_jefe(), 1.0);
    }

    #[test]
    fn tras_el_trillador_llega_la_cosechadora() {
        let mut amenazas = Amenazas::nuevas();
        avanzar(&mut amenazas, ESPERA_DEL_PRIMER_JEFE + 0.5);
        assert_eq!(
            derribar_al_trillador(&mut amenazas),
            Some(Suceso::JefeDerribado)
        );
        assert_eq!(amenazas.jefes().count(), 0);
        let espera = avanzar(&mut amenazas, ESPERA_DE_LA_COSECHADORA - 1.0);
        assert!(!espera.contains(&Suceso::CosechadoraLlega));
        let llegada = avanzar(&mut amenazas, 7.0);
        assert!(llegada.contains(&Suceso::CosechadoraLlega));
        assert!(!llegada.contains(&Suceso::JefeAparece));
        assert_eq!(amenazas.vida_del_jefe(), 1.0);
        assert_eq!(amenazas.seniales_de_puntos_debiles().count(), 2);
    }
}
