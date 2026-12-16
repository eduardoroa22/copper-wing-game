use glam::{Vec2, Vec3};

use super::simulacion::Simulacion;

const MARGEN_DE_UNA_MINA: f32 = 7.0;
const ALTURA_SOBRE_EL_AGUA: f32 = 4.0;
const ALTURA_DE_LOS_POSTES: f32 = -9.0;
const MARGEN_DE_UN_POSTE: f32 = 6.0;
const VISTA_DE_LOS_POSTES: f32 = -75.0;
const VISTA_DE_LAS_MINAS: f32 = 1.15;
const FUERZA_HACIA_EL_PASO: f32 = 0.45;

pub fn empuje_sobre_el_agua(simulacion: &Simulacion, vista: f32) -> Vec2 {
    let Some(arrozal) = &simulacion.arrozal else {
        return Vec2::ZERO;
    };
    let yo = simulacion.nave.posicion();
    let mut empuje = Vec2::ZERO;
    let cercana = |mina: &Vec3| mina.z > vista * VISTA_DE_LAS_MINAS && mina.z < 3.0;
    for mina in simulacion.amenazas.lugares_de_las_minas().filter(cercana) {
        let separacion = yo - mina.truncate();
        let distancia = separacion.length();
        if distancia < MARGEN_DE_UNA_MINA {
            empuje += separacion.normalize_or(Vec2::Y) * (1.0 - distancia / MARGEN_DE_UNA_MINA);
        }
    }
    if yo.y < ALTURA_DE_LOS_POSTES {
        for poste in arrozal.postes() {
            let separacion = yo.x - poste.x;
            let cerca = separacion.abs() < MARGEN_DE_UN_POSTE;
            if cerca && poste.y > VISTA_DE_LOS_POSTES && poste.y < 2.0 {
                empuje.x += separacion.signum() * (1.0 - separacion.abs() / MARGEN_DE_UN_POSTE);
            }
        }
    }
    let hondura = arrozal.nivel() + ALTURA_SOBRE_EL_AGUA - yo.y;
    empuje.y += hondura.max(0.0) * 0.4;
    let paso = arrozal
        .esclusas()
        .and_then(|esclusas| esclusas.altura_segura(vista));
    if let Some((altura, sentido)) = paso {
        let falta = (altura - yo.y) * sentido;
        empuje.y += falta.max(0.0) * sentido * FUERZA_HACIA_EL_PASO;
    }
    empuje * 3.0
}

pub fn empuje_de_la_drenadora(simulacion: &Simulacion) -> Vec2 {
    let (Some(drenadora), Some(arrozal)) = (&simulacion.drenadora, &simulacion.arrozal) else {
        return Vec2::ZERO;
    };
    drenadora.rumbo_seguro(simulacion.nave.posicion(), arrozal.nivel())
}

pub fn valvula_a_tiro(simulacion: &Simulacion, centro: Vec3) -> bool {
    let alcance = 20.0;
    simulacion.drenadora.as_ref().is_some_and(|drenadora| {
        drenadora.pide_una_bomba()
            && drenadora
                .blancos()
                .iter()
                .any(|valvula| valvula.centro.distance(centro) < alcance)
    })
}

pub fn blancos_sobre_el_agua(simulacion: &Simulacion) -> Option<Vec3> {
    let a_tiro = |blanco: &Vec3| blanco.z > -230.0 && blanco.z < -30.0;
    let del_jefe = simulacion.drenadora.as_ref().map(|jefe| jefe.blancos());
    let cercano = del_jefe
        .into_iter()
        .flatten()
        .map(|blanco| blanco.centro)
        .max_by(|uno, otro| uno.z.total_cmp(&otro.z));
    if cercano.is_some() {
        return cercano;
    }
    simulacion
        .amenazas
        .blancos_flotantes()
        .find(a_tiro)
        .or_else(|| {
            let ruedas = simulacion.arrozal.as_ref()?.blancos(0.0);
            ruedas
                .into_iter()
                .map(|rueda| rueda.centro)
                .find(|rueda| rueda.z > -200.0 && rueda.z < -60.0)
        })
}
