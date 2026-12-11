use std::f32::consts::TAU;

use super::contrato::ActoInterior;
use crate::juego::cosechadora::BOCA_DEL_MODELO;
use crate::juego::modelos::Modelos;
use crate::juego::resaltes::RESALTE_DE_SEMILLA;
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resalte, Resplandor};

const RITMO_DE_EMERGENCIA: f32 = 1.2;
const COLOR_DE_EMERGENCIA: [f32; 3] = [2.2, 0.18, 0.07];
const BRILLO_MINIMO_DE_EMERGENCIA: f32 = 0.2;
const FONDO_DE_LOS_BRILLOS: f32 = -120.0;
const FRENTE_DE_LOS_BRILLOS: f32 = 6.0;
const RADIO_DEL_BRILLO_DE_EMERGENCIA: f32 = 6.0;
const COLOR_DEL_BRILLO_DE_EMERGENCIA: [f32; 4] = [1.3, 0.08, 0.03, 0.3];
const RADIO_DE_LA_BOCA: f32 = 0.11;
const COLOR_DE_LA_BOCA: [f32; 4] = [1.7, 0.62, 0.12, 0.6];
const NUCLEO_DE_LA_BOCA: [f32; 3] = [1.0, 0.86, 0.55];
const TAMANIO_DEL_NUCLEO_DE_LA_BOCA: f32 = 0.35;

pub fn componer_incursion(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let incursion = &simulacion.incursion;
    if incursion.en_interior() {
        componer_el_conducto(simulacion, modelos, escena);
    }
    if incursion.acto() == ActoInterior::Succion {
        componer_la_succion(simulacion, modelos, escena);
    }
    componer_sabotaje(simulacion, modelos, escena);
    componer_fuga(simulacion, modelos, escena);
    incursion.escribir_aviso(escena);
}

pub fn componer_sabotaje(_simulacion: &Simulacion, _modelos: &Modelos, _escena: &mut Escena) {}

pub fn componer_fuga(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    super::escena_de_fuga::componer_la_fuga(simulacion, modelos, escena);
}

pub fn pulso_de_emergencia(tiempo: f32) -> f32 {
    0.5 + 0.5 * (tiempo * TAU * RITMO_DE_EMERGENCIA).sin()
}

fn componer_el_conducto(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let tunel = &simulacion.tunel;
    let pulso = pulso_de_emergencia(simulacion.persecucion.tiempo());
    let encendido = BRILLO_MINIMO_DE_EMERGENCIA + (1.0 - BRILLO_MINIMO_DE_EMERGENCIA) * pulso;
    escena.agregar_varios(modelos.acero_del_conducto, tunel.paneles(true));
    escena.agregar_varios(modelos.costilla_del_conducto, tunel.paneles(false));
    let resalte = Resalte::NEUTRO.con_destello(COLOR_DE_EMERGENCIA, encendido);
    escena.agregar_varios_resaltados(modelos.luz_de_emergencia, tunel.luces(), resalte);
    let brillos = tunel
        .luces()
        .step_by(2)
        .map(|luz| luz.w_axis.truncate())
        .filter(|lugar| lugar.z > FONDO_DE_LOS_BRILLOS && lugar.z < FRENTE_DE_LOS_BRILLOS)
        .map(move |lugar| {
            Resplandor::redondo(
                lugar,
                RADIO_DEL_BRILLO_DE_EMERGENCIA,
                COLOR_DEL_BRILLO_DE_EMERGENCIA,
            )
            .atenuado(encendido)
        });
    escena.agregar_resplandores(brillos);
}

fn componer_la_succion(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let incursion = &simulacion.incursion;
    let forma = simulacion
        .amenazas
        .cosechadora(simulacion.persecucion.centro());
    let tamanio = forma.x_axis.truncate().length();
    let avance = incursion.avance_de_la_succion();
    let boca = Resplandor::redondo(
        forma.transform_point3(BOCA_DEL_MODELO),
        RADIO_DE_LA_BOCA * tamanio * (0.6 + 0.4 * avance),
        COLOR_DE_LA_BOCA,
    )
    .atenuado(0.55 + 0.45 * avance)
    .con_nucleo(NUCLEO_DE_LA_BOCA, TAMANIO_DEL_NUCLEO_DE_LA_BOCA);
    escena.agregar_resplandor(boca);
    escena.agregar_varios(modelos.chatarra, incursion.piezas_succionadas(false));
    escena.agregar_varios_resaltados(
        modelos.semilla_dorada,
        incursion.piezas_succionadas(true),
        RESALTE_DE_SEMILLA,
    );
}
