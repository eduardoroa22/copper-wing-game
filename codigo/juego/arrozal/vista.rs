use glam::{Mat4, Vec3};

use super::Arrozal;
use super::laguna::Adorno;
use super::parcelas::parcelas_a_la_vista;
use crate::juego::modelos::Modelos;
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resplandor};

const HALO_DEL_FAROL: [f32; 4] = [0.12, 0.85, 0.76, 0.0];
const RADIO_DEL_HALO: f32 = 2.4;
const CAIDA_DEL_FAROL: f32 = 1.3;
const LUGAR_DE_LA_BARCA: Vec3 = Vec3::new(9.0, 0.9, 12.0);

pub fn componer_el_arrozal(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let Some(arrozal) = &simulacion.arrozal else {
        return;
    };
    componer_las_parcelas(arrozal, modelos, escena);
    componer_la_laguna(arrozal, modelos, escena);
    let del_campo = modelos.escenario.arrozal;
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
    if let Some(bagre) = &arrozal.bagre {
        escena.agregar_resplandores(bagre.sombra(arrozal.nivel()).into_iter());
    }
    escena.agregar_resplandores(arrozal.espuma.brillos());
}

fn componer_la_laguna(arrozal: &Arrozal, modelos: &Modelos, escena: &mut Escena) {
    let Some(laguna) = &arrozal.laguna else {
        return;
    };
    let del_campo = modelos.escenario.arrozal;
    for (adorno, forma) in laguna.adornos(arrozal.avance, arrozal.nivel()) {
        match adorno {
            Adorno::Nenufares => escena.agregar(del_campo.nenufares, forma),
            Adorno::Barca => {
                escena.agregar(
                    del_campo.barca,
                    forma * Mat4::from_translation(Vec3::Y * 0.6),
                );
            }
        }
    }
    escena.agregar_varios(
        del_campo.barro,
        laguna.lecho(arrozal.avance, arrozal.nivel()),
    );
}

fn componer_las_parcelas(arrozal: &Arrozal, modelos: &Modelos, escena: &mut Escena) {
    let del_campo = modelos.escenario.arrozal;
    let crecida = Mat4::from_translation(Vec3::Y * arrozal.crecida());
    for parcela in parcelas_a_la_vista(arrozal.avance) {
        if !arrozal
            .orilla
            .muestra(parcela.forma.w_axis.z, arrozal.avance)
        {
            continue;
        }
        let a_flote = crecida * parcela.forma;
        escena.agregar(del_campo.bordo, a_flote);
        if parcela.esta_sembrada {
            escena.agregar(del_campo.plantones, a_flote);
        }
        let giro = Mat4::from_rotation_y(parcela.giro_de_la_casa);
        if parcela.esta_seca {
            escena.agregar(del_campo.barro, a_flote);
        }
        if parcela.tiene_barca {
            let varada = Mat4::from_translation(LUGAR_DE_LA_BARCA) * giro;
            escena.agregar(
                del_campo.barca,
                a_flote * varada * Mat4::from_rotation_z(0.24),
            );
        }
        if parcela.tiene_casa {
            escena.agregar(del_campo.casa, parcela.forma * giro);
        }
    }
}
