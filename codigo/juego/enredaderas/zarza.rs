use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::{Ramaje, Trazado, trazar};
use crate::motor::Resplandor;
use crate::utilidades::{Azar, avance_entre};

const RUMBOS: [(f32, f32); 4] = [(0.62, 0.35), (2.5, -0.3), (3.75, 0.3), (5.6, -0.35)];
const LARGO: f32 = 21.0;
const RADIO_DE_LA_ESPIRAL: f32 = 3.2;
const VUELTAS: f32 = 1.4;
const GIRO_LENTO: f32 = 0.6;
const MECIDO: f32 = 1.2;
const TRAMOS: usize = 22;
const GROSOR: f32 = 1.8;
const PUNTA: f32 = 0.28;
const LARGO_DE_HOJA: f32 = 4.2;
const DURACION_DEL_ESTALLIDO: f32 = 0.9;
const ESPORAS: usize = 36;
const HOJAS_SUELTAS: usize = 14;
const EMPUJE_DE_ESPORAS: f32 = 34.0;
const EMPUJE_DE_HOJAS: f32 = 22.0;
const FRENADO: f32 = 3.0;
const CAIDA_DE_HOJAS: f32 = 9.0;
const RADIO_DEL_FOGONAZO: f32 = 15.0;
const ORO: [f32; 4] = [1.0, 0.76, 0.22, 0.0];
const ORO_SUAVE: [f32; 4] = [0.55, 0.42, 0.12, 0.0];
const RADIO_DEL_CORAZON: f32 = 7.0;
const SEMILLA: u32 = 9090;

pub fn ramaje_de_zarza(centro: Vec3, tiempo: f32, crecimiento: f32) -> Ramaje {
    let mut ramaje = Ramaje::default();
    let estirado = estirar(crecimiento);
    for (indice, (angulo, hondura)) in RUMBOS.iter().enumerate() {
        let rumbo = Vec3::new(angulo.cos(), angulo.sin() * 0.85, *hondura).normalize();
        let lado = rumbo.cross(Vec3::Z).normalize_or(Vec3::X);
        let arriba = lado.cross(rumbo);
        let fase = indice as f32 * 1.7;
        let camino = |avance: f32| {
            let vuelta = avance * VUELTAS * TAU + fase + tiempo * GIRO_LENTO;
            let radio = RADIO_DE_LA_ESPIRAL * (0.2 + avance);
            let mecido = (tiempo * 1.8 + fase).sin() * MECIDO * avance * avance;
            centro
                + rumbo * avance * LARGO
                + (lado * vuelta.cos() + arriba * vuelta.sin()) * radio
                + arriba * mecido
        };
        let trazado = Trazado {
            tramos: TRAMOS,
            grosor: GROSOR,
            punta: PUNTA,
            hojas_cada: 2,
            largo_de_hoja: LARGO_DE_HOJA,
            crecimiento: estirado,
            tiempo,
            brillo_de_la_punta: 1.0 - avance_entre(tiempo, 0.3, 1.2),
        };
        trazar(camino, &trazado, &mut ramaje);
    }
    let pulso = 0.75 + 0.25 * (tiempo * 4.0).sin();
    ramaje.brillos.push(
        Resplandor::redondo(centro, RADIO_DEL_CORAZON * crecimiento.min(1.0), ORO_SUAVE)
            .atenuado(pulso * crecimiento.min(1.0)),
    );
    estallar(centro, tiempo, &mut ramaje);
    ramaje
}

fn estirar(crecimiento: f32) -> f32 {
    let avance = crecimiento.clamp(0.0, 1.0);
    let rebote = 1.0 + 2.2 * (avance - 1.0).powi(3) + 1.2 * (avance - 1.0).powi(2);
    rebote.max(0.0)
}

fn rumbo_al_azar(azar: &mut Azar) -> Vec3 {
    Vec3::new(
        azar.entre(-1.0, 1.0),
        azar.entre(-1.0, 1.0),
        azar.entre(-0.6, 0.6),
    )
    .normalize_or(Vec3::Y)
}

fn estallar(centro: Vec3, tiempo: f32, ramaje: &mut Ramaje) {
    if tiempo >= DURACION_DEL_ESTALLIDO {
        return;
    }
    let avance = tiempo / DURACION_DEL_ESTALLIDO;
    let recorrido = (1.0 - (-tiempo * FRENADO).exp()) / FRENADO;
    let mut azar = Azar::nuevo(SEMILLA);
    let apagado = (1.0 - avance).powf(1.3);
    for _ in 0..ESPORAS {
        let rumbo = rumbo_al_azar(&mut azar);
        let empuje = EMPUJE_DE_ESPORAS * azar.entre(0.6, 1.2);
        ramaje.brillos.push(
            Resplandor::redondo(
                centro + rumbo * empuje * recorrido,
                0.9 * (1.0 - avance * 0.5),
                ORO,
            )
            .con_nucleo([1.0, 0.95, 0.75], 0.3)
            .atenuado(apagado),
        );
    }
    for indice in 0..HOJAS_SUELTAS {
        let rumbo = rumbo_al_azar(&mut azar);
        let empuje = EMPUJE_DE_HOJAS * azar.entre(0.7, 1.3);
        let lugar =
            centro + rumbo * empuje * recorrido - Vec3::Y * CAIDA_DE_HOJAS * tiempo * tiempo;
        let giro = Quat::from_rotation_arc(Vec3::Z, rumbo)
            * Quat::from_rotation_x(tiempo * 9.0 + indice as f32);
        ramaje.hojas.push(Mat4::from_scale_rotation_translation(
            Vec3::splat(LARGO_DE_HOJA * 0.7 * (1.0 - avance * 0.6)),
            giro,
            lugar,
        ));
    }
    let fogonazo = 1.0 - avance_entre(tiempo, 0.0, 0.45);
    if fogonazo > 0.0 {
        ramaje.brillos.push(
            Resplandor::redondo(centro, RADIO_DEL_FOGONAZO * (0.4 + avance * 1.5), ORO)
                .con_nucleo([1.0, 0.97, 0.85], 0.2)
                .atenuado(fogonazo),
        );
    }
}
