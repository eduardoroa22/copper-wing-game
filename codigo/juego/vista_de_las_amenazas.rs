use glam::Mat4;

use super::modelos::Modelos;
use super::piezas::{Piezas, TODAS_LAS_PIEZAS};
use super::resaltes::{
    RESALTE_ALIADO, RESALTE_ENEMIGO, resalte_con_impacto, resalte_de_la_cosechadora,
    resalte_de_pieza,
};
use super::rescate::Rescate;
use super::simulacion::Simulacion;
use crate::motor::{Escena, Resplandor};

pub fn componer_la_cosechadora(
    simulacion: &Simulacion,
    modelos: &Modelos,
    horizonte: Mat4,
    escena: &mut Escena,
) {
    let amenazas = &simulacion.amenazas;
    if !amenazas.se_ve_la_cosechadora() {
        return;
    }
    let centro = simulacion.persecucion.centro();
    modelos.poner_la_cosechadora(
        escena,
        horizonte * amenazas.cosechadora(centro),
        resalte_de_la_cosechadora(amenazas.lejania_de_la_cosechadora()),
    );
    let brillos = amenazas.resplandores_de_la_cosechadora(centro);
    escena.agregar_resplandores(brillos.into_iter().map(|brillo| Resplandor {
        centro: horizonte.transform_point3(brillo.centro),
        ..brillo
    }));
}

pub fn componer_piezas(piezas: &Piezas, modelos: &Modelos, escena: &mut Escena) {
    for pieza in TODAS_LAS_PIEZAS {
        let ajuste = modelos.ajuste_de_pieza(pieza);
        let de_esta_pieza = piezas
            .iter()
            .filter(|(otra, _, _)| *otra == pieza)
            .map(|(_, forma, fuerza)| (*forma * ajuste, *fuerza));
        let (quietas, destellando): (Vec<_>, Vec<_>) =
            de_esta_pieza.partition(|(_, fuerza)| *fuerza <= 0.0);
        escena.agregar_varios_resaltados(
            modelos.de_pieza(pieza),
            quietas.into_iter().map(|(forma, _)| forma),
            resalte_de_pieza(pieza),
        );
        for (forma, fuerza) in destellando {
            let resalte = resalte_con_impacto(resalte_de_pieza(pieza), fuerza);
            escena.agregar_resaltado(modelos.de_pieza(pieza), forma, resalte);
        }
    }
}

pub fn componer_el_rescate(rescate: &Rescate, modelos: &Modelos, escena: &mut Escena) {
    if let Some(forma) = rescate.nave() {
        escena.agregar_resaltado(modelos.garza, forma, RESALTE_ALIADO);
    }
    if let Some((forma, actuacion)) = rescate.piloto() {
        escena.agregar_animado(modelos.mateo, forma, actuacion);
    }
    escena.agregar_varios_resaltados(modelos.segador, rescate.segadores(), RESALTE_ENEMIGO);
    escena.agregar_resplandores(rescate.brillos().into_iter());
}
