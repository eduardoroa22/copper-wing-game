use glam::{Mat4, Vec3};

use super::enjambre::{Acoso, Enjambre};
use super::sucesos::Suceso;
use super::trillador::Trillador;

const ESPERA_DEL_PRIMER_JEFE: f32 = 28.0;
const ESPERA_ENTRE_JEFES: f32 = 40.0;
const VIDA_DEL_PRIMER_JEFE: u32 = 45;
const VIDA_EXTRA_POR_DERROTA: u32 = 15;

pub struct Baja {
    pub lugar: Vec3,
    pub suceso: Suceso,
}

pub struct Amenazas {
    enjambre: Enjambre,
    jefe: Option<Trillador>,
    espera_del_jefe: f32,
    jefes_derrotados: u32,
}

impl Amenazas {
    pub fn nuevas() -> Self {
        Self {
            enjambre: Enjambre::nuevo(),
            jefe: None,
            espera_del_jefe: ESPERA_DEL_PRIMER_JEFE,
            jefes_derrotados: 0,
        }
    }

    pub fn actualizar(&mut self, delta: f32, mut acoso: Acoso, sucesos: &mut Vec<Suceso>) {
        let objetivo = acoso.objetivo;
        acoso.hay_tregua = self.jefe.is_some();
        self.enjambre.actualizar(delta, acoso);
        match &mut self.jefe {
            Some(jefe) => {
                if jefe.actualizar(delta, objetivo) {
                    sucesos.push(Suceso::JefeEmbiste);
                }
            }
            None => {
                self.espera_del_jefe -= delta;
                if self.espera_del_jefe <= 0.0 {
                    let vida =
                        VIDA_DEL_PRIMER_JEFE + VIDA_EXTRA_POR_DERROTA * self.jefes_derrotados;
                    self.jefe = Some(Trillador::nuevo(vida, objetivo));
                    sucesos.push(Suceso::JefeAparece);
                }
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
        let impacto = self.jefe.as_mut()?.recibir_disparo(punto, radio)?;
        if !impacto.fue_destruido {
            return Some(Baja {
                lugar: impacto.lugar,
                suceso: Suceso::ImpactoEnJefe,
            });
        }
        self.jefe = None;
        self.jefes_derrotados += 1;
        self.espera_del_jefe = ESPERA_ENTRE_JEFES;
        Some(Baja {
            lugar: impacto.lugar,
            suceso: Suceso::JefeDerribado,
        })
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        if let Some(segador) = self.enjambre.derribar_en(lugar, radio) {
            return Some(segador);
        }
        let jefe = self.jefe.as_ref()?;
        jefe.toca(lugar, radio).then(|| jefe.posicion())
    }

    pub fn vida_del_jefe(&self) -> f32 {
        self.jefe.as_ref().map_or(0.0, Trillador::vida_restante)
    }

    pub fn segadores(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.enjambre.transformaciones()
    }

    pub fn jefes(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.jefe.iter().map(Trillador::transformacion)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Amenazas, ESPERA_DEL_PRIMER_JEFE, VIDA_DEL_PRIMER_JEFE};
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
            };
            amenazas.actualizar(1.0 / 60.0, acoso, &mut sucesos);
        }
        sucesos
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
    fn derribar_al_jefe_lo_retira_y_lo_anuncia() {
        let mut amenazas = Amenazas::nuevas();
        avanzar(&mut amenazas, ESPERA_DEL_PRIMER_JEFE + 0.5);
        let lugar = amenazas.jefe.as_ref().map(|jefe| jefe.posicion());
        let lugar = lugar.unwrap_or(Vec3::ZERO);
        let mut ultimo = None;
        for _ in 0..VIDA_DEL_PRIMER_JEFE {
            ultimo = amenazas.recibir_disparo(lugar, 0.5).map(|baja| baja.suceso);
        }
        assert_eq!(ultimo, Some(Suceso::JefeDerribado));
        assert_eq!(amenazas.jefes().count(), 0);
    }
}
