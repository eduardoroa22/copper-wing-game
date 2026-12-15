use glam::Mat4;

use super::modelos::Modelos;
use super::resaltes::{RESALTE_DE_SILO, RESALTE_ENEMIGO};
use super::simulacion::Simulacion;
use super::vista_de_las_amenazas::componer_piezas;
use crate::motor::Escena;

pub fn horizonte_de(simulacion: &Simulacion) -> Mat4 {
    simulacion
        .arena
        .as_ref()
        .map_or(Mat4::IDENTITY, |arena| arena.vista_del_horizonte())
}

pub fn componer_la_arena(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let Some(arena) = &simulacion.arena else {
        return;
    };
    componer_piezas(&arena.piezas(), modelos, escena);
    escena.agregar_varios_resaltados(modelos.silo, arena.silos(), RESALTE_DE_SILO);
    escena.agregar_varios_resaltados(modelos.segador, arena.segadores(), RESALTE_ENEMIGO);
    escena.agregar_resplandores(arena.balizas());
    escena.agregar_resplandores(arena.polen());
}
