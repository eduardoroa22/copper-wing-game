use glam::Vec3;

use super::Simulacion;
use crate::juego::sucesos::Suceso;

const LUGAR_DE_LA_SALIDA: Vec3 = Vec3::new(0.0, 0.0, -45.0);

pub fn temblor_de(suceso: Suceso) -> Option<f32> {
    match suceso {
        Suceso::SegadorDerribado => Some(0.14),
        Suceso::EspantapajarosDerribado => Some(0.18),
        Suceso::FumigadorDerribado | Suceso::FumigadorDerribadoATiempo => Some(0.25),
        Suceso::SiloRoto | Suceso::EstallidoCargado => Some(0.30),
        Suceso::PuntoDebilRoto | Suceso::BocaAbierta => Some(0.40),
        Suceso::CompuertaDeFuga => Some(0.30),
        Suceso::JefeDerribado | Suceso::CosechadoraVencida | Suceso::IncursionIniciada => {
            Some(0.90)
        }
        Suceso::JefeEmbiste => Some(0.2),
        Suceso::TamborAlDescubierto => Some(0.4),
        Suceso::JefeSobrecalentado => Some(0.3),
        Suceso::Derrape => Some(0.08),
        Suceso::Sacacorchos => Some(0.16),
        Suceso::VueltaEnU => Some(0.14),
        Suceso::RoceHeroico => Some(0.08),
        Suceso::EngranajeAtascado => Some(0.35),
        Suceso::ReguladorRoto => Some(0.45),
        Suceso::SalidaAlCielo => Some(0.55),
        Suceso::ChatarraAvisa => Some(0.12),
        Suceso::MinaEstalla => Some(0.22),
        Suceso::EscudoRoto => Some(0.2),
        Suceso::DesgranadoraDerribada => Some(0.16),
        Suceso::EscotillaRota | Suceso::EmpacadoraDerribada => Some(0.25),
        Suceso::TolvaDerribada | Suceso::TrasplantadoraDerribada => Some(0.5),
        Suceso::AchicadoraRota => Some(0.35),
        Suceso::PisadaColosal => Some(0.16),
        Suceso::MangueraRota | Suceso::RodillaRota | Suceso::VisorRoto => Some(0.4),
        Suceso::DrenadoraSeLevanta | Suceso::OlaGigante => Some(0.6),
        Suceso::DrenadoraCae => Some(0.8),
        Suceso::DepositoRevienta => Some(0.9),
        Suceso::EsclusaAbierta => Some(0.28),
        Suceso::TolvaLlega => Some(0.15),
        Suceso::DisparoDeRemache => Some(0.05),
        Suceso::MisilEstalla => Some(0.12),
        Suceso::ChasquidoEstalla => Some(0.05),
        Suceso::TruenoEstalla => Some(0.6),
        _ => None,
    }
}

impl Simulacion {
    pub(super) fn reaccionar(&mut self, sucesos: &mut Vec<Suceso>) {
        let mut banco_nuevo = false;
        for suceso in sucesos.iter() {
            if let Some(fuerza) = temblor_de(*suceso) {
                self.persecucion.sacudir(fuerza);
            }
            if *suceso == Suceso::FumigadorEscapa {
                banco_nuevo |= self.banco.activar();
            }
            if *suceso == Suceso::SalidaAlCielo {
                self.efectos.estallar_por(*suceso, LUGAR_DE_LA_SALIDA);
            }
        }
        if banco_nuevo {
            sucesos.push(Suceso::BancoDeNiebla);
        }
    }

    pub(super) fn refrescar_con_el_riego(&mut self, cruzo_un_chorro: bool) {
        if cruzo_un_chorro {
            self.arsenal.refrescar();
            self.efectos.rociar();
            self.sucesos.push(Suceso::AnilloRefresca);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::temblor_de;
    use crate::juego::sucesos::Suceso;

    #[test]
    fn el_temblor_crece_con_lo_que_se_rompe() {
        let segador = temblor_de(Suceso::SegadorDerribado).unwrap_or(0.0);
        let silo = temblor_de(Suceso::SiloRoto).unwrap_or(0.0);
        let jefe = temblor_de(Suceso::JefeDerribado).unwrap_or(0.0);
        let derrape = temblor_de(Suceso::Derrape).unwrap_or(0.0);
        assert!(derrape > 0.0 && derrape < segador);
        assert!(segador < silo && silo < jefe);
        assert!(jefe < 1.0);
        assert_eq!(temblor_de(Suceso::Disparo), None);
        assert_eq!(temblor_de(Suceso::GolpeALaNave), None);
    }
}
