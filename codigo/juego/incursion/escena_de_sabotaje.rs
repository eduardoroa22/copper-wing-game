use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec2, Vec3};

use super::compuerta::{Compuerta, Ranura};
use super::contrato::ActoInterior;
use super::engranaje::{Engranaje, RADIO_DEL_ENGRANAJE};
use super::escena_de_la_camara::componer_la_camara;
use super::modelos_del_interior::{Lienzo, LienzoDeEscena, Parte};
use super::obstaculos::ObstaculosInteriores;
use super::rodillo::Rodillo;
use crate::juego::modelos::Modelos;
use crate::juego::resaltes::{RESALTE_ENEMIGO, resalte_con_impacto};
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resalte, Resplandor};

const BORDE_DE_MAQUINA: Resalte = Resalte::de_borde([1.0, 0.32, 0.08], 0.35);
const BORDE_DEL_ENGRANAJE: Resalte = Resalte::de_borde([1.0, 0.45, 0.12], 0.75);
const COLOR_DEL_FILO: [f32; 4] = [1.6, 0.62, 0.1, 0.4];
const COLOR_DE_BALIZA: [f32; 4] = [1.8, 0.12, 0.05, 0.45];
const COLOR_DEL_RIEL: [f32; 4] = [1.4, 0.8, 0.12, 0.35];
const COLOR_DEL_EJE: [f32; 4] = [1.6, 0.6, 0.1, 0.4];
const COLOR_DE_LA_MARCA: [f32; 4] = [0.7, 1.2, 0.25, 0.3];
const COLOR_DE_LA_ENREDADERA: [f32; 4] = [0.3, 1.1, 0.35, 0.3];
const RITMO_DEL_PARPADEO: f32 = 6.0;
const COLOR_DE_LA_LUZ: [f32; 3] = [2.2, 0.18, 0.07];
const ENREDADERAS: usize = 16;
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

fn componer_engranaje(
    engranaje: &Engranaje,
    tiempo: f32,
    hay_bombas: bool,
    lienzo: &mut impl Lienzo,
) {
    let forma = engranaje.forma();
    lienzo.poner(Parte::Engranaje, forma, BORDE_DEL_ENGRANAJE);
    let resalte_del_eje = resalte_con_impacto(Resalte::NEUTRO, engranaje.destello());
    lienzo.poner(Parte::Eje, forma, resalte_del_eje);
    let centro = engranaje.centro() + Vec3::Z * 3.0;
    let fuerza = if engranaje.esta_frenado() { 0.45 } else { 1.0 };
    lienzo.brillar(
        Resplandor::redondo(centro, 6.5 + 3.0 * engranaje.destello(), COLOR_DEL_EJE)
            .con_nucleo([1.0, 0.85, 0.5], 0.3)
            .atenuado(fuerza),
    );
    if engranaje.esta_atascado() {
        componer_enredaderas(engranaje, lienzo);
        return;
    }
    if hay_bombas {
        let pulso = 0.6 + 0.4 * (tiempo * TAU * 1.5).sin();
        for cuarto in 0..4 {
            let angulo = cuarto as f32 * TAU / 4.0 + tiempo * 0.8;
            let lugar = centro + (Vec2::from_angle(angulo) * 10.5).extend(0.0);
            lienzo.brillar(Resplandor::redondo(lugar, 1.8, COLOR_DE_LA_MARCA).atenuado(pulso));
        }
    }
}

fn componer_enredaderas(engranaje: &Engranaje, lienzo: &mut impl Lienzo) {
    let centro = engranaje.centro();
    for indice in 0..ENREDADERAS {
        let angulo = indice as f32 / ENREDADERAS as f32 * TAU + 0.37 * (indice % 3) as f32;
        let radio = RADIO_DEL_ENGRANAJE * (0.45 + 0.55 * ((indice * 7) % 5) as f32 / 4.0);
        let lugar = centro + (Vec2::from_angle(angulo) * radio).extend(1.8);
        let giro = Quat::from_rotation_z(angulo + 0.9 + 0.4 * (indice % 2) as f32);
        let forma = Mat4::from_scale_rotation_translation(Vec3::new(9.0, 1.0, 1.0), giro, lugar);
        lienzo.poner(Parte::Enredadera, forma, Resalte::NEUTRO);
    }
    for tercio in 0..3 {
        let angulo = tercio as f32 * TAU / 3.0 + 0.5;
        let lugar = centro + (Vec2::from_angle(angulo) * RADIO_DEL_ENGRANAJE * 0.7).extend(2.5);
        lienzo.brillar(Resplandor::redondo(lugar, 7.0, COLOR_DE_LA_ENREDADERA));
    }
}
