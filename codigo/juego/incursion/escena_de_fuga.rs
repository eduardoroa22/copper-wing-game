use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::contrato::ActoInterior;
use super::derrumbe::estallidos_del_pasillo;
use super::fuga::{FugaInterior, Viga};
use crate::juego::cosechadora::{BOCA_DEL_MODELO, Etapa};
use crate::juego::luces_de_la_cosechadora::{brasas_de_la_boca, humo_de_la_retirada};
use crate::juego::modelos::Modelos;
use crate::juego::resaltes::{RESALTE_DE_SEMILLA, RESALTE_ENEMIGO};
use crate::juego::simulacion::Simulacion;
use crate::motor::{Escena, Resalte, Resplandor};

const LUGAR_DE_LA_SALIDA: Vec3 = Vec3::new(0.0, 0.0, -175.0);
const RADIO_DE_LA_SALIDA: (f32, f32) = (8.0, 40.0);
const ANCHO_DE_LA_SALIDA: (f32, f32) = (4.0, 38.0);
const COLOR_DE_LA_SALIDA: [f32; 4] = [1.25, 1.1, 0.82, 0.75];
const NUCLEO_DE_LA_SALIDA: [f32; 3] = [1.0, 0.98, 0.9];
const TAMANIO_DEL_NUCLEO_DE_LA_SALIDA: f32 = 0.55;
const RADIO_DEL_HALO_DE_LA_SALIDA: (f32, f32) = (24.0, 120.0);
const COLOR_DEL_HALO_DE_LA_SALIDA: [f32; 4] = [0.9, 0.7, 0.42, 0.22];
const COLOR_DEL_AVISO_DE_VIGA: [f32; 3] = [1.0, 0.45, 0.08];
const RITMO_DEL_AVISO_DE_VIGA: f32 = 4.0;
const DESTELLO_DEL_AVISO: (f32, f32) = (0.3, 0.7);
const RADIO_DE_LA_CHISPA_DE_VIGA: f32 = 4.5;
const COLOR_DE_LA_CHISPA_DE_VIGA: [f32; 4] = [2.0, 0.75, 0.15, 0.35];
const RITMO_DE_LAS_CHISPAS: f32 = 23.0;

pub fn componer_la_fuga(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    let tiempo = simulacion.persecucion.tiempo();
    if let Some(fuga) = fuga_en_curso(simulacion) {
        let torrente = &fuga.torrente;
        escena.agregar_varios_resaltados(
            modelos.semilla_dorada,
            torrente.transformaciones(true),
            RESALTE_DE_SEMILLA,
        );
        escena.agregar_varios(modelos.chatarra, torrente.transformaciones(false));
        for viga in &fuga.vigas {
            escena.agregar_resaltado(
                modelos.chatarra,
                viga.forma(),
                resalte_de_viga(fuga, viga, tiempo),
            );
            escena.agregar_varios(modelos.chispa, viga.filos().into_iter());
        }
    }
    escena.agregar_resplandores(resplandores_de_la_fuga(simulacion));
}

pub fn resplandores_de_la_fuga(simulacion: &Simulacion) -> impl Iterator<Item = Resplandor> + '_ {
    let tiempo = simulacion.persecucion.tiempo();
    let fuga = fuga_en_curso(simulacion);
    let torrente = fuga.into_iter().flat_map(|fuga| fuga.torrente.brillos());
    let chispas = fuga.into_iter().flat_map(move |fuga| {
        fuga.vigas
            .iter()
            .flat_map(move |viga| chispas_de_viga(viga, tiempo))
    });
    let salida = fuga
        .into_iter()
        .flat_map(|fuga| luz_de_salida(fuga.apertura_de_salida()));
    let derrumbe = fuga
        .into_iter()
        .flat_map(|fuga| estallidos_del_pasillo(fuga.tiempo()));
    torrente
        .chain(derrumbe)
        .chain(chispas)
        .chain(salida)
        .chain(retirada(simulacion, tiempo))
}

fn fuga_en_curso(simulacion: &Simulacion) -> Option<&FugaInterior> {
    let incursion = &simulacion.incursion;
    (incursion.acto() == ActoInterior::Fuga).then_some(&incursion.fuga)
}

fn resalte_de_viga(fuga: &FugaInterior, viga: &Viga, tiempo: f32) -> Resalte {
    let pulso = 0.5 + 0.5 * (tiempo * TAU * RITMO_DEL_AVISO_DE_VIGA).sin();
    let (minimo, maximo) = DESTELLO_DEL_AVISO;
    let fuerza = (minimo + (maximo - minimo) * pulso) * (0.4 + 0.6 * fuga.aviso_de_viga(viga));
    RESALTE_ENEMIGO.con_destello(COLOR_DEL_AVISO_DE_VIGA, fuerza)
}

fn chispas_de_viga(viga: &Viga, tiempo: f32) -> impl Iterator<Item = Resplandor> {
    let medio = viga.plan.medio;
    let eje = if medio.x >= medio.y {
        Vec2::new(medio.x, 0.0)
    } else {
        Vec2::new(0.0, medio.y)
    };
    let centro = viga.plan.centro;
    let profundidad = viga.profundidad;
    [-1.0f32, 1.0].into_iter().map(move |lado| {
        let chisporroteo = 0.55 + 0.45 * (tiempo * RITMO_DE_LAS_CHISPAS + lado * 1.7).sin();
        Resplandor::redondo(
            (centro + eje * lado).extend(profundidad),
            RADIO_DE_LA_CHISPA_DE_VIGA,
            COLOR_DE_LA_CHISPA_DE_VIGA,
        )
        .atenuado(chisporroteo)
    })
}

fn entre((desde, hasta): (f32, f32), avance: f32) -> f32 {
    desde + (hasta - desde) * avance
}

fn luz_de_salida(apertura: f32) -> [Resplandor; 2] {
    let halo = Resplandor::redondo(
        LUGAR_DE_LA_SALIDA,
        entre(RADIO_DEL_HALO_DE_LA_SALIDA, apertura),
        COLOR_DEL_HALO_DE_LA_SALIDA,
    )
    .atenuado(0.5 + 0.5 * apertura);
    let puerta = Resplandor::redondo(
        LUGAR_DE_LA_SALIDA,
        entre(RADIO_DE_LA_SALIDA, apertura),
        COLOR_DE_LA_SALIDA,
    )
    .alargado(Vec3::X * entre(ANCHO_DE_LA_SALIDA, apertura))
    .con_nucleo(NUCLEO_DE_LA_SALIDA, TAMANIO_DEL_NUCLEO_DE_LA_SALIDA);
    [halo, puerta]
}

fn retirada(simulacion: &Simulacion, tiempo: f32) -> impl Iterator<Item = Resplandor> + '_ {
    let amenazas = &simulacion.amenazas;
    let se_retira = amenazas.etapa_de_la_cosechadora() == Etapa::Retirada;
    let forma = se_retira.then(|| amenazas.cosechadora(simulacion.persecucion.centro()));
    forma.into_iter().flat_map(move |forma| {
        humo_de_la_retirada(forma, tiempo).chain(std::iter::once(brasas_de_la_boca(
            forma,
            tiempo,
            BOCA_DEL_MODELO,
        )))
    })
}
