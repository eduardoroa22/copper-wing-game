use glam::Vec3;

use super::guion::{INICIO_DEL_DESPEGUE, MOMENTO_DEL_ARRANQUE};
use super::puestos::de_cobre;
use crate::juego::propulsor::{
    COLOR_EXTERIOR, Empuje, TOBERA_DEL_MODELO, Tobera, componer_tobera, muestras_para,
};
use crate::motor::{Escena, Resplandor};
use crate::utilidades::{Azar, avance_entre};

const TOBERA: Vec3 = Vec3::new(0.144, -0.528, -1.95);
const CHIMENEA: Vec3 = Vec3::new(-0.144, 1.25, 0.816);
const COLOR_DEL_HUMO: [f32; 3] = [0.42, 0.38, 0.34];
const COLOR_DEL_FOGONAZO: [f32; 4] = [1.0, 0.85, 0.55, 0.0];
const INICIO_DE_LAS_REVOLUCIONES: f32 = INICIO_DEL_DESPEGUE + 5.0;
const PAUSA_ENTRE_TOSIDOS: f32 = 0.2;
const VIDA_DE_UN_TOSIDO: f32 = 1.6;
const PAUSA_ENTRE_BOCANADAS: f32 = 0.05;
const BOCANADAS_DEL_ARRANQUE: usize = 30;
const VIDA_DE_UNA_BOCANADA: f32 = 2.2;
const CRECIMIENTO_DE_UNA_BOCANADA: f32 = 1.5;
const SUBIDA_DEL_HUMO: f32 = 0.8;
const DURACION_DEL_FOGONAZO: f32 = 0.15;
const SEMILLA_DEL_HUMO: u32 = 55;
const TAMANIO_EN_EL_TALLER: f32 = TOBERA.z / TOBERA_DEL_MODELO.z;
const VELOCIDAD_DE_LA_CORRIENTE: f32 = 9.0;
const EMPUJE_DE_LA_SALIDA: f32 = 0.6;
const DURACION_DE_LA_SALIDA: f32 = 1.2;

struct Bocanada {
    nacimiento: f32,
    radio: (f32, f32),
    cobertura: f32,
    vida: f32,
    semilla: u32,
}

fn humo(bocanada: &Bocanada, tiempo: f32) -> Option<Resplandor> {
    let edad = tiempo - bocanada.nacimiento;
    if !(0.0..bocanada.vida).contains(&edad) {
        return None;
    }
    let mut azar = Azar::nuevo(bocanada.semilla);
    let deriva = Vec3::new(
        azar.entre(-1.0, 1.0),
        azar.entre(0.0, 0.6),
        azar.entre(-0.4, 1.0),
    );
    let lugar = de_cobre(bocanada.nacimiento, CHIMENEA)
        + Vec3::Y * SUBIDA_DEL_HUMO * edad
        + deriva * edad * 0.9;
    let crecimiento = (edad / CRECIMIENTO_DE_UNA_BOCANADA).min(1.0).sqrt();
    let (inicial, maximo) = bocanada.radio;
    let radio = inicial + (maximo - inicial) * crecimiento * azar.entre(0.8, 1.15);
    let cobertura =
        bocanada.cobertura * (1.0 - avance_entre(edad, bocanada.vida * 0.55, bocanada.vida));
    let [rojo, verde, azul] = COLOR_DEL_HUMO;
    Some(Resplandor::redondo(
        lugar,
        radio,
        [
            rojo * cobertura,
            verde * cobertura,
            azul * cobertura,
            cobertura,
        ],
    ))
}

fn tosidos() -> impl Iterator<Item = Bocanada> {
    let cantidad =
        ((MOMENTO_DEL_ARRANQUE - INICIO_DE_LAS_REVOLUCIONES) / PAUSA_ENTRE_TOSIDOS) as u32;
    (0..cantidad).map(|indice| Bocanada {
        nacimiento: INICIO_DE_LAS_REVOLUCIONES + indice as f32 * PAUSA_ENTRE_TOSIDOS,
        radio: (0.3, 1.2),
        cobertura: 0.45,
        vida: VIDA_DE_UN_TOSIDO,
        semilla: SEMILLA_DEL_HUMO + 100 + indice,
    })
}

fn nube_del_arranque() -> impl Iterator<Item = Bocanada> {
    (0..BOCANADAS_DEL_ARRANQUE as u32).map(|indice| Bocanada {
        nacimiento: MOMENTO_DEL_ARRANQUE + indice as f32 * PAUSA_ENTRE_BOCANADAS,
        radio: (0.8, 4.0),
        cobertura: 0.6,
        vida: VIDA_DE_UNA_BOCANADA,
        semilla: SEMILLA_DEL_HUMO + indice,
    })
}

fn tobera(tiempo: f32) -> Tobera {
    let lugar = de_cobre(tiempo, TOBERA);
    Tobera {
        color: COLOR_EXTERIOR,
        lugar,
        atras: (de_cobre(tiempo, TOBERA - Vec3::Z) - lugar).normalize_or(Vec3::NEG_Z),
        derecha: (de_cobre(tiempo, TOBERA + Vec3::X) - lugar).normalize_or(Vec3::X),
        arriba: Vec3::Y,
        tamanio: TAMANIO_EN_EL_TALLER,
    }
}

fn empuje(tiempo: f32) -> Empuje {
    let revoluciones = avance_entre(tiempo, INICIO_DE_LAS_REVOLUCIONES, MOMENTO_DEL_ARRANQUE);
    let salida = avance_entre(
        tiempo,
        MOMENTO_DEL_ARRANQUE,
        MOMENTO_DEL_ARRANQUE + DURACION_DE_LA_SALIDA,
    );
    Empuje {
        intensidad: revoluciones,
        turbo: EMPUJE_DE_LA_SALIDA * salida,
        fase: tiempo * VELOCIDAD_DE_LA_CORRIENTE,
        tiempo,
        muestras: muestras_para(1.0),
    }
}

pub fn poner_despegue(escena: &mut Escena, tiempo: f32) {
    if tiempo < INICIO_DEL_DESPEGUE {
        return;
    }
    escena.agregar_resplandores(
        tosidos()
            .chain(nube_del_arranque())
            .filter_map(|bocanada| humo(&bocanada, tiempo)),
    );
    componer_tobera(escena, &tobera(tiempo), &empuje(tiempo));
    let desde_el_arranque = tiempo - MOMENTO_DEL_ARRANQUE;
    if (0.0..DURACION_DEL_FOGONAZO).contains(&desde_el_arranque) {
        let apagado = 1.0 - desde_el_arranque / DURACION_DEL_FOGONAZO;
        escena.agregar_resplandor(
            Resplandor::redondo(de_cobre(tiempo, TOBERA), 1.2, COLOR_DEL_FOGONAZO)
                .con_nucleo([1.0, 0.95, 0.8], 0.4)
                .atenuado(apagado),
        );
    }
}
