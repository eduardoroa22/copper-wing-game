use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::camara_de_carga::CamaraDeCarga;
use super::esfera_de_contencion::componer_la_esfera;
use super::modelos_del_interior::{Lienzo, Parte};
use super::regulador::{Regulador, TAMANIO_DEL_REGULADOR};
use crate::juego::resaltes::{RESALTE_ENEMIGO, resalte_con_impacto};
use crate::motor::{Resalte, Resplandor};

const NUCLEO_DE_LA_COSECHA: Vec3 = Vec3::new(0.0, 0.0, -205.0);
const COLOR_DE_LA_COSECHA: [f32; 4] = [1.4, 0.95, 0.25, 0.4];
const COLOR_DEL_VIDRIO: [f32; 4] = [1.3, 0.85, 0.2, 0.32];
const COLOR_DE_LA_CARGA: [f32; 4] = [1.8, 0.62, 0.1, 0.5];
const COLOR_DEL_FARO: [f32; 4] = [1.8, 0.1, 0.04, 0.45];
const COLOR_DE_LAS_CHISPAS: [f32; 4] = [1.6, 0.7, 0.2, 0.4];
const RESALTE_DEL_REGULADOR: Resalte = Resalte::de_borde([1.0, 0.55, 0.15], 0.6);
const RESALTE_ROTO: Resalte =
    Resalte::de_borde([1.0, 0.3, 0.05], 0.3).con_destello([0.07, 0.05, 0.05], 0.7);
const GROSOR_DEL_HAZ: f32 = 0.45;
const ALTURA_DEL_FARO: f32 = 0.47;

pub fn componer_la_camara(camara: &CamaraDeCarga, tiempo: f32, lienzo: &mut impl Lienzo) {
    if !camara.esta_activa() {
        return;
    }
    let vivos = camara
        .reguladores
        .iter()
        .filter(|regulador| !regulador.esta_roto())
        .count();
    let firmeza = vivos as f32 / camara.reguladores.len() as f32;
    let brillo_de_la_cosecha = 0.35 + 0.65 * firmeza;
    componer_la_esfera(NUCLEO_DE_LA_COSECHA, firmeza, tiempo, lienzo);
    lienzo.brillar(
        Resplandor::redondo(NUCLEO_DE_LA_COSECHA, 26.0, COLOR_DE_LA_COSECHA)
            .con_nucleo([1.0, 0.92, 0.6], 0.25)
            .atenuado(brillo_de_la_cosecha),
    );
    for regulador in &camara.reguladores {
        if regulador.esta_roto() {
            componer_roto(regulador, tiempo, lienzo);
        } else {
            componer_vivo(regulador, tiempo, lienzo);
        }
    }
    for forma in camara.defensa.transformaciones() {
        lienzo.poner(Parte::Segador, forma, RESALTE_ENEMIGO);
    }
}

fn componer_vivo(regulador: &Regulador, tiempo: f32, lienzo: &mut impl Lienzo) {
    let resalte = resalte_con_impacto(RESALTE_DEL_REGULADOR, regulador.destello());
    lienzo.poner(Parte::Regulador, regulador.forma(), resalte);
    lienzo.poner(Parte::Rombo, regulador.rombo(), Resalte::NEUTRO);
    lienzo.poner(
        Parte::Haz,
        haz(regulador.nucleo(), NUCLEO_DE_LA_COSECHA),
        Resalte::NEUTRO,
    );
    lienzo.brillar(Resplandor::redondo(
        regulador.nucleo(),
        6.5,
        COLOR_DEL_VIDRIO,
    ));
    let faro = regulador.lugar + Vec3::Y * ALTURA_DEL_FARO * TAMANIO_DEL_REGULADOR;
    let latido = 0.5 + 0.5 * (tiempo * TAU * 1.2).sin();
    let carga = regulador.carga();
    lienzo.brillar(
        Resplandor::redondo(faro, 2.6 + 1.5 * carga, COLOR_DEL_FARO)
            .atenuado(0.4 + 0.6 * latido.max(carga)),
    );
    if carga > 0.0 {
        lienzo.brillar(
            Resplandor::redondo(regulador.boca(), 9.0 - 6.0 * carga, COLOR_DE_LA_CARGA)
                .con_nucleo([1.0, 0.9, 0.6], 0.2 + 0.3 * carga)
                .atenuado(0.3 + 0.7 * carga),
        );
    }
}

fn componer_roto(regulador: &Regulador, tiempo: f32, lienzo: &mut impl Lienzo) {
    lienzo.poner(Parte::Regulador, regulador.forma(), RESALTE_ROTO);
    let apagado = (1.0 - regulador.tiempo_roto() * 0.25).max(0.25);
    for chispa in 0..2 {
        let fase = tiempo * 9.0 + chispa as f32 * 2.1;
        let desvio = Vec3::new(fase.sin() * 2.5, (fase * 1.3).cos() * 3.0, 3.0);
        let parpadeo = 0.5 + 0.5 * (fase * 2.7).sin();
        lienzo.brillar(
            Resplandor::redondo(regulador.nucleo() + desvio, 1.8, COLOR_DE_LAS_CHISPAS)
                .atenuado(parpadeo * apagado),
        );
    }
}

fn haz(desde: Vec3, hasta: Vec3) -> Mat4 {
    let tramo = hasta - desde;
    let giro = Quat::from_rotation_arc(Vec3::Z, tramo.normalize_or(Vec3::NEG_Z));
    Mat4::from_scale_rotation_translation(
        Vec3::new(GROSOR_DEL_HAZ, GROSOR_DEL_HAZ, tramo.length()),
        giro,
        desde + tramo * 0.5,
    )
}
