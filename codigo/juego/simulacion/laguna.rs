use glam::Vec3;

use super::Simulacion;
use crate::juego::amenazas::Blanco;
use crate::juego::drenadora::{Drenadora, Fase, PasoDeDrenadora};
use crate::juego::explosiones::Estallido;
use crate::juego::nave::RADIO_DE_CHOQUE;
use crate::juego::nivel::{Aguamansa, Nivel, Sector};
use crate::juego::sucesos::Suceso;

const LUGAR_DEL_REVENTON: Vec3 = Vec3::new(0.0, -8.0, -96.0);
const SALPICADURA_DE_UNA_PISADA: usize = 60;
const SEMILLAS_DEL_DEPOSITO: usize = 14;
const CURACION_ENTRE_FASES: u32 = 1;

impl Simulacion {
    pub fn ante_la_drenadora(fase: Fase) -> Self {
        let mut simulacion =
            Self::empezar(Nivel::de(&Aguamansa, false).repetir_desde(Sector::Laguna));
        simulacion.llamar_a_la_drenadora(fase);
        simulacion
    }

    pub(super) fn entrar_en_la_laguna(&mut self, ya_dentro: bool) {
        if let Some(arrozal) = &mut self.arrozal {
            arrozal.abrir_la_laguna(ya_dentro);
        }
        self.llamar_a_la_drenadora(Fase::Llegada);
    }

    pub(super) fn llamar_a_la_drenadora(&mut self, fase: Fase) {
        if fase != Fase::Llegada {
            self.nivel.callar();
        }
        self.drenadora = Some(Drenadora::desde(fase));
    }

    pub(super) fn pelear_con_la_drenadora(&mut self, delta: f32) {
        let (Some(drenadora), Some(arrozal)) = (&mut self.drenadora, &mut self.arrozal) else {
            return;
        };
        if drenadora.pide_una_bomba() {
            self.arsenal.asegurar_bombas(1);
        }
        drenadora.actualizar(PasoDeDrenadora {
            delta,
            nave: self.nave.posicion(),
            nivel: arrozal.nivel(),
            trampa: self.arsenal.trampa(),
            hay_tregua: self.nave.esta_derribada(),
            disparos: &mut self.tiros_enemigos,
            sucesos: &mut self.sucesos,
        });
        arrozal.beber(drenadora.metros_bebidos(), drenadora.prisa_del_agua());
        self.contar_la_pelea();
    }

    fn contar_la_pelea(&mut self) {
        let nuevos = self.sucesos.clone();
        for suceso in nuevos {
            match suceso {
                Suceso::DrenadoraSeLevanta | Suceso::DrenadoraSeDesploma => {
                    (0..CURACION_ENTRE_FASES).for_each(|_| self.nave.curar());
                    self.tiros_enemigos.vaciar();
                }
                Suceso::DrenadoraCae | Suceso::PisadaColosal => {
                    if let Some(arrozal) = &mut self.arrozal {
                        arrozal.salpicar(LUGAR_DEL_REVENTON, SALPICADURA_DE_UNA_PISADA);
                    }
                }
                Suceso::GrietaEnElDeposito => {
                    self.grietas += 1;
                    let vuelta = self.grietas as f32 * 2.4;
                    let desvio = Vec3::new(vuelta.cos() * 26.0, vuelta.sin().abs() * 14.0, 0.0);
                    self.efectos
                        .encender(Estallido::DerriboMediano, LUGAR_DEL_REVENTON + desvio);
                }
                Suceso::DepositoRevienta => {
                    self.tiros_enemigos.vaciar();
                    self.efectos.estallar_por(suceso, LUGAR_DEL_REVENTON);
                    self.recolectables
                        .soltar(LUGAR_DEL_REVENTON.with_y(6.0), SEMILLAS_DEL_DEPOSITO);
                }
                _ => {}
            }
        }
    }

    pub(super) fn blancos_de_la_drenadora(&self) -> Vec<Blanco> {
        self.drenadora
            .as_ref()
            .map(Drenadora::blancos)
            .unwrap_or_default()
    }

    pub(super) fn choque_con_la_drenadora(&mut self) -> Option<Vec3> {
        let nivel = self.arrozal.as_ref()?.nivel();
        self.drenadora
            .as_mut()?
            .chocar_con(self.nave.posicion(), RADIO_DE_CHOQUE, nivel)
    }
}
