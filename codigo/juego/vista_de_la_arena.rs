use glam::Mat4;

use super::arena::Arena;
use super::modelos::Modelos;
use super::resaltes::{RESALTE_DE_SILO, RESALTE_ENEMIGO, resalte_con_impacto};
use super::simulacion::Simulacion;
use super::vista_de_las_amenazas::componer_piezas;
use crate::motor::Escena;

const FUERZA_DEL_DESTELLO: f32 = 0.6;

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
    componer_el_trillador(arena, modelos, escena);
    componer_la_nodriza(arena, modelos, escena);
    escena.agregar_resplandores(arena.balizas());
    escena.agregar_resplandores(arena.polen());
}

fn componer_el_trillador(arena: &Arena, modelos: &Modelos, escena: &mut Escena) {
    let (Some(jefe), Some(formas)) = (arena.trillador(), arena.formas_del_trillador()) else {
        return;
    };
    let fuerza = if jefe.destella() {
        FUERZA_DEL_DESTELLO
    } else {
        0.0
    };
    let resalte = resalte_con_impacto(RESALTE_ENEMIGO, fuerza);
    let piezas = &modelos.trillador;
    escena.agregar_resaltado(piezas.cuerpo, formas.cuerpo, resalte);
    escena.agregar_resaltado(piezas.rodillo, formas.rodillo, resalte);
    escena.agregar_resaltado(piezas.nucleo, formas.nucleo, resalte);
    escena.agregar_varios(modelos.punto_debil, arena.senial_del_nucleo().into_iter());
    escena.agregar_resplandores(arena.brillos_del_trillador());
}

fn componer_la_nodriza(arena: &Arena, modelos: &Modelos, escena: &mut Escena) {
    let Some(formas) = arena.formas_de_la_nodriza() else {
        return;
    };
    escena.agregar_resaltado(modelos.cosechadora, formas.casco, RESALTE_ENEMIGO);
    escena.agregar_resaltado(modelos.tambor, formas.tambor, RESALTE_ENEMIGO);
    escena.agregar_varios(
        modelos.punto_debil,
        arena.seniales_de_la_nodriza().into_iter(),
    );
    escena.agregar_resplandores(arena.brillos_de_la_nodriza().into_iter());
}
