use glam::{Mat4, Vec3};

use super::compuerta::{Compuerta, RADIO_DE_LA_RUEDA};
use super::muros::muros_a_la_vista;
use crate::juego::modelos::Modelos;
use crate::juego::resaltes::{RESALTE_ALIADO, RESALTE_DEL_CAMPO};
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resplandor};

const LUZ_DEL_PASO: [f32; 4] = [0.12, 0.85, 0.76, 0.0];
const LUZ_DE_LA_RUEDA: [f32; 4] = [1.1, 0.75, 0.18, 0.0];
const NUCLEO_DE_LA_RUEDA: [f32; 3] = [1.0, 0.92, 0.6];
const FAROLES_DEL_MURO: [Vec3; 2] = [Vec3::new(-42.0, 9.0, 0.0), Vec3::new(42.0, 9.0, 0.0)];
const FAROLES_DEL_BORDE: [f32; 5] = [-34.0, -17.0, 0.0, 17.0, 34.0];
const RADIO_DEL_FAROL: f32 = 2.6;

pub fn componer_las_esclusas(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let Some(esclusas) = simulacion
        .arrozal
        .as_ref()
        .and_then(|arrozal| arrozal.esclusas())
    else {
        return;
    };
    let piezas = modelos.escenario.esclusas;
    escena.agregar_varios_resaltados(
        piezas.muro,
        muros_a_la_vista(esclusas.boca, esclusas.fondo),
        RESALTE_DEL_CAMPO,
    );
    let del_muro = modelos.escenario.arrozal.farol;
    for muro in muros_a_la_vista(esclusas.boca, esclusas.fondo) {
        let lado = usize::from(muro.w_axis.x > 0.0);
        let lugar = FAROLES_DEL_MURO[lado] + Vec3::Z * (muro.w_axis.z + 10.0);
        escena.agregar(del_muro, Mat4::from_translation(lugar));
        escena.agregar_resplandores(
            [Resplandor::redondo(lugar, RADIO_DEL_FAROL, LUZ_DEL_PASO)].into_iter(),
        );
    }
    for compuerta in &esclusas.compuertas {
        let lugar = Mat4::from_translation(Vec3::Z * compuerta.lejania);
        escena.agregar_resaltado(piezas.marco, lugar, RESALTE_DEL_CAMPO);
        escena.agregar_resaltado(
            piezas.plancha,
            compuerta.forma_de_la_plancha(),
            RESALTE_DEL_CAMPO,
        );
        let liston = Vec3::new(0.0, compuerta.borde(), compuerta.lejania + 2.1);
        escena.agregar(piezas.liston, Mat4::from_translation(liston));
        escena.agregar_resaltado(piezas.rueda, compuerta.forma_de_la_rueda(), RESALTE_ALIADO);
        escena.agregar_resplandores(luces_de(compuerta));
    }
}

fn luces_de(compuerta: &Compuerta) -> impl Iterator<Item = Resplandor> {
    let borde = Vec3::new(0.0, compuerta.borde(), compuerta.lejania + 1.8);
    let faroles = FAROLES_DEL_BORDE
        .into_iter()
        .map(move |x| Resplandor::redondo(borde + Vec3::X * x, RADIO_DEL_FAROL, LUZ_DEL_PASO));
    let rueda = (!compuerta.esta_abierta()).then(|| {
        Resplandor::redondo(
            compuerta.rueda() + Vec3::Z * 0.8,
            RADIO_DE_LA_RUEDA * 1.7,
            LUZ_DE_LA_RUEDA,
        )
        .con_nucleo(NUCLEO_DE_LA_RUEDA, 0.16)
    });
    faroles.chain(rueda)
}
