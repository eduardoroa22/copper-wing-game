use super::Nivel;
use super::guion::{Frase, GRAN_COSECHA};
use super::guion_de_aguamansa::{ACHICADORA, ACHICADORA_ROTA, BAGRE, TRASPLANTADORA};
use super::guion_de_la_arena::PERIMETRO;
use super::guion_de_la_drenadora::{DEPOSITO, OLA, PATAS, VALVULA_TRABADA};
use super::guion_de_los_ataques::{CONTACTO_A_LAS_SEIS, EMPACADORA, TOLVA, TOLVA_DERRIBADA};
use super::guion_del_asedio::{HAZ, TAMBOR, TAMBOR_FRENADO};
use super::guion_del_rescate::{
    AUXILIO, DESGRANADORA, DESPEDIDA, MINAS, RETIRADA, SALVADO, TERRAZAS_LIMPIAS,
};
use super::guion_del_trillador::{NUCLEO_ABIERTO, PUAS};
use crate::juego::sucesos::Suceso;

fn bloque_para(suceso: Suceso) -> Option<&'static [Frase]> {
    match suceso {
        Suceso::AtaqueDesdeAtras => Some(&CONTACTO_A_LAS_SEIS),
        Suceso::TolvaLlega => Some(&TOLVA),
        Suceso::EmpacadoraLlega => Some(&EMPACADORA),
        Suceso::TolvaDerribada => Some(&TOLVA_DERRIBADA),
        Suceso::MateoPideAyuda => Some(&AUXILIO),
        Suceso::MateoSalvado => Some(&SALVADO),
        Suceso::MateoSeDespide => Some(&DESPEDIDA),
        Suceso::MateoSeRetira => Some(&RETIRADA),
        Suceso::DesgranadoraALaCola => Some(&DESGRANADORA),
        Suceso::MinasALaVista => Some(&MINAS),
        Suceso::TerrazasLimpias => Some(&TERRAZAS_LIMPIAS),
        Suceso::OjoApunta => Some(&HAZ),
        Suceso::TamborAlDescubierto => Some(&TAMBOR),
        Suceso::TamborFrenado => Some(&TAMBOR_FRENADO),
        Suceso::JefePreparaPuas => Some(&PUAS),
        Suceso::JefeSobrecalentado => Some(&NUCLEO_ABIERTO),
        Suceso::PerimetroAvisa => Some(&PERIMETRO),
        Suceso::DrenadoraSeLevanta => Some(&PATAS),
        Suceso::DrenadoraCae => Some(&DEPOSITO),
        Suceso::ValvulaTrabada => Some(&VALVULA_TRABADA),
        Suceso::DepositoRevienta => Some(&OLA),
        Suceso::AchicadoraLlega => Some(&ACHICADORA),
        Suceso::AchicadoraRota => Some(&ACHICADORA_ROTA),
        Suceso::TrasplantadoraLlega => Some(&TRASPLANTADORA),
        Suceso::PasaElBagre => Some(&BAGRE),
        Suceso::GranCosecha => Some(&GRAN_COSECHA),
        _ => None,
    }
}

impl Nivel {
    pub(super) fn avisar_la_primera_vez(&mut self, suceso: Suceso) {
        let Some(bloque) = bloque_para(suceso) else {
            return;
        };
        if self.avisados.contains(&suceso) {
            return;
        }
        self.avisados.push(suceso);
        self.intercalar(bloque);
    }
}
