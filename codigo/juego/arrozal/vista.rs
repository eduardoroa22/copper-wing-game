use glam::{Mat4, Vec3};

use super::parcelas::parcelas_a_la_vista;
use crate::juego::modelos::Modelos;
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resplandor};

const HALO_DEL_FAROL: [f32; 4] = [0.12, 0.85, 0.76, 0.0];
const RADIO_DEL_HALO: f32 = 2.4;
const CAIDA_DEL_FAROL: f32 = 1.3;

pub fn componer_el_arrozal(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let Some(arrozal) = &simulacion.arrozal else {
        return;
    };
    let del_campo = modelos.escenario.arrozal;
    for parcela in parcelas_a_la_vista(arrozal.avance) {
        escena.agregar(del_campo.bordo, parcela.forma);
        if parcela.esta_sembrada {
            escena.agregar(del_campo.plantones, parcela.forma);
        }
        if parcela.tiene_casa {
            let giro = Mat4::from_rotation_y(parcela.giro_de_la_casa);
            escena.agregar(del_campo.casa, parcela.forma * giro);
        }
    }
    escena.agregar_varios(del_campo.poste, arrozal.postes.formas());
    let faroles = arrozal.postes.faroles();
    escena.agregar_varios(
        del_campo.farol,
        faroles.map(|lugar| Mat4::from_translation(lugar - Vec3::Y * CAIDA_DEL_FAROL)),
    );
    escena.agregar_resplandores(arrozal.postes.faroles().map(|lugar| {
        Resplandor::redondo(
            lugar - Vec3::Y * CAIDA_DEL_FAROL,
            RADIO_DEL_HALO,
            HALO_DEL_FAROL,
        )
    }));
    escena.agregar_resplandores(arrozal.espuma.brillos());
}
