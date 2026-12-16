use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::compuerta::{Compuerta, Ranura};
use super::contrato::ActoInterior;
use super::escena_de_la_camara::componer_la_camara;
use super::escena_del_engranaje::componer_engranaje;
use super::modelos_del_interior::{Lienzo, LienzoDeEscena, Parte};
use super::obstaculos::ObstaculosInteriores;
use super::rodillo::Rodillo;
use crate::juego::modelos::Modelos;
use crate::juego::resaltes::RESALTE_ENEMIGO;
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resalte, Resplandor};

const BORDE_DE_MAQUINA: Resalte = Resalte::de_borde([1.0, 0.32, 0.08], 0.35);
const COLOR_DEL_FILO: [f32; 4] = [1.6, 0.62, 0.1, 0.4];
const COLOR_DE_BALIZA: [f32; 4] = [1.8, 0.12, 0.05, 0.45];
const COLOR_DEL_RIEL: [f32; 4] = [1.4, 0.8, 0.12, 0.35];
const RITMO_DEL_PARPADEO: f32 = 6.0;
const COLOR_DE_LA_LUZ: [f32; 3] = [2.2, 0.18, 0.07];
const FONDO_VISIBLE: f32 = -275.0;

pub fn componer_sabotaje(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let mut lienzo = LienzoDeEscena { escena, modelos };
    componer_el_sabotaje_en(simulacion, &mut lienzo);
}

pub fn componer_el_sabotaje_en(simulacion: &Simulacion, lienzo: &mut impl Lienzo) {
    let incursion = &simulacion.incursion;
    let tiempo = simulacion.persecucion.tiempo();
    match incursion.acto() {
        ActoInterior::Conducto => {
            let hay_bombas = simulacion.arsenal.bombas() > 0;
            componer_obstaculos(&incursion.obstaculos, tiempo, hay_bombas, lienzo);
        }
        ActoInterior::Camara => componer_la_camara(&incursion.camara, tiempo, lienzo),
        _ => {}
    }
}

fn componer_obstaculos(
    obstaculos: &ObstaculosInteriores,
    tiempo: f32,
    hay_bombas: bool,
    lienzo: &mut impl Lienzo,
) {
    for compuerta in obstaculos
        .compuertas
        .iter()
        .filter(|pieza| pieza.z > FONDO_VISIBLE)
    {
        componer_compuerta(compuerta, tiempo, lienzo);
    }
    for rodillo in obstaculos
        .rodillos
        .iter()
        .filter(|pieza| pieza.z > FONDO_VISIBLE)
    {
        componer_rodillo(rodillo, lienzo);
    }
    for engranaje in obstaculos
        .engranajes
        .iter()
        .filter(|pieza| pieza.z > FONDO_VISIBLE)
    {
        componer_engranaje(engranaje, tiempo, hay_bombas, lienzo);
    }
    for forma in obstaculos.escoltas.transformaciones() {
        lienzo.poner(Parte::Segador, forma, RESALTE_ENEMIGO);
    }
}

fn componer_compuerta(compuerta: &Compuerta, tiempo: f32, lienzo: &mut impl Lienzo) {
    let parpadeo = if compuerta.esta_por_cerrar() {
        0.35 + 0.65 * (0.5 + 0.5 * (tiempo * TAU * RITMO_DEL_PARPADEO).sin())
    } else {
        0.55
    };
    let largo_del_filo = match compuerta.ranura() {
        Ranura::Vertical => Vec3::Y * 20.0,
        Ranura::Horizontal => Vec3::X * 30.0,
    };
    for marco in compuerta.marcos() {
        lienzo.poner(Parte::Marco, marco, BORDE_DE_MAQUINA);
    }
    let baliza = Resalte::NEUTRO.con_destello(COLOR_DE_LA_LUZ, parpadeo);
    for hoja in compuerta.hojas() {
        lienzo.poner(Parte::Hoja, hoja.forma, BORDE_DE_MAQUINA);
        let caja =
            Mat4::from_scale_rotation_translation(Vec3::splat(1.2), Quat::IDENTITY, hoja.baliza);
        lienzo.poner(Parte::Baliza, caja, baliza);
        lienzo.brillar(
            Resplandor::redondo(hoja.filo, 1.6, COLOR_DEL_FILO)
                .alargado(largo_del_filo)
                .atenuado(parpadeo),
        );
        lienzo.brillar(
            Resplandor::redondo(hoja.baliza, 2.2, COLOR_DE_BALIZA)
                .con_nucleo([1.0, 0.6, 0.5], 0.3)
                .atenuado(0.4 + 0.6 * parpadeo),
        );
    }
}

fn componer_rodillo(rodillo: &Rodillo, lienzo: &mut impl Lienzo) {
    lienzo.poner(Parte::Rodillo, rodillo.forma(), BORDE_DE_MAQUINA);
    for riel in rodillo.rieles() {
        lienzo.poner(Parte::Riel, riel, Resalte::NEUTRO);
    }
    for soporte in rodillo.soportes() {
        lienzo.poner(Parte::Soporte, soporte, BORDE_DE_MAQUINA);
    }
    for extremo in rodillo.extremos() {
        lienzo.brillar(Resplandor::redondo(extremo, 2.6, COLOR_DEL_RIEL));
    }
}
