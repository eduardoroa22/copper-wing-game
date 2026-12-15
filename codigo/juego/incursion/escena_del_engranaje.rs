use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Vec2, Vec3};

use super::engranaje::{Engranaje, RADIO_DEL_ENGRANAJE};
use super::malla_del_engranaje::{
    ALTURA_DE_LAS_LAMPARAS, ANGULOS_DE_LAS_LAMPARAS, RADIO_DE_LAS_LAMPARAS,
};
use super::modelos_del_interior::{Lienzo, Parte};
use crate::juego::enredaderas::{Ramaje, Trazado, trazar};
use crate::juego::resaltes::resalte_con_impacto;
use crate::motor::{Resalte, Resplandor};
use crate::utilidades::Azar;

const BORDE_DEL_ENGRANAJE: Resalte = Resalte::de_borde([1.0, 0.45, 0.12], 0.75);
const COLOR_DEL_EJE: [f32; 4] = [1.6, 0.6, 0.1, 0.4];
const COLOR_DE_LA_MARCA: [f32; 4] = [0.7, 1.2, 0.25, 0.3];
const COLOR_DE_LA_ENREDADERA: [f32; 4] = [0.3, 1.1, 0.35, 0.3];
const ROJO_DE_LAMPARA: [f32; 4] = [1.9, 0.1, 0.04, 0.4];
const NARANJA_DE_CHISPA: [f32; 4] = [1.6, 0.7, 0.15, 0.0];
const GIRO_DE_LOS_FAROS: f32 = 5.5;
const LARGO_DEL_HAZ: f32 = 2.6;
const CHISPAS_POR_ROCE: u32 = 10;
const RITMO_DE_CHISPAS: f32 = 2.8;
const VIDA_DE_CHISPA: f32 = 0.35;
const RAPIDEZ_DE_CHISPA: f32 = 22.0;
const CAIDA_DE_CHISPA: f32 = 14.0;
const RADIO_DEL_ROCE: f32 = RADIO_DEL_ENGRANAJE + 3.0;
const ENREDADERAS_EN_LA_LLANTA: usize = 5;
const DELANTE_DEL_DISCO: f32 = 2.1;
const VAIVEN: f32 = 1.1;
const ENREDADERAS_EN_LOS_RAYOS: [f32; 2] = [2.2, 4.0];

pub fn componer_engranaje(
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
    componer_lamparas(engranaje, tiempo, lienzo);
    if engranaje.esta_atascado() {
        componer_enredaderas(engranaje, tiempo, lienzo);
        return;
    }
    componer_chispas(engranaje, tiempo, lienzo);
    if hay_bombas {
        let pulso = 0.6 + 0.4 * (tiempo * TAU * 1.5).sin();
        for cuarto in 0..4 {
            let angulo = cuarto as f32 * TAU / 4.0 + tiempo * 0.8;
            let lugar = centro + (Vec2::from_angle(angulo) * 10.5).extend(0.0);
            lienzo.brillar(Resplandor::redondo(lugar, 1.8, COLOR_DE_LA_MARCA).atenuado(pulso));
        }
    }
}

fn componer_lamparas(engranaje: &Engranaje, tiempo: f32, lienzo: &mut impl Lienzo) {
    let forma = engranaje.forma();
    for (numero, angulo) in ANGULOS_DE_LAS_LAMPARAS.iter().enumerate() {
        let local =
            (Vec2::from_angle(*angulo) * RADIO_DE_LAS_LAMPARAS).extend(ALTURA_DE_LAS_LAMPARAS);
        let lugar = forma.transform_point3(local);
        let barrido = tiempo * GIRO_DE_LOS_FAROS + numero as f32 * 2.1;
        let haz = Vec2::from_angle(barrido).extend(0.35).normalize() * LARGO_DEL_HAZ;
        lienzo.brillar(
            Resplandor::redondo(lugar + haz, 1.1, ROJO_DE_LAMPARA)
                .alargado(haz)
                .atenuado(0.85),
        );
        let destello = 0.55 + 0.45 * barrido.sin().max(0.0);
        lienzo.brillar(
            Resplandor::redondo(lugar, 2.2, ROJO_DE_LAMPARA)
                .con_nucleo([1.0, 0.55, 0.45], 0.3)
                .atenuado(destello),
        );
    }
}

fn componer_chispas(engranaje: &Engranaje, tiempo: f32, lienzo: &mut impl Lienzo) {
    let sentido = engranaje.velocidad().signum();
    let cantidad = if engranaje.esta_frenado() {
        CHISPAS_POR_ROCE / 2
    } else {
        CHISPAS_POR_ROCE
    };
    for (lado, angulo) in [FRAC_PI_2, -FRAC_PI_2].into_iter().enumerate() {
        let radial = Vec2::from_angle(angulo);
        let base = engranaje.centro() + (radial * RADIO_DEL_ROCE).extend(1.5);
        let tangente = radial.perp() * sentido;
        for chispa in 0..cantidad {
            let reloj = tiempo * RITMO_DE_CHISPAS + chispa as f32 * 0.618 + lado as f32 * 0.31;
            let avance = reloj.fract();
            let mut azar = Azar::nuevo(reloj.floor() as u32 * 97 + chispa * 13 + lado as u32 + 1);
            let desvio = Vec3::new(
                azar.entre(-0.5, 0.5),
                azar.entre(-0.5, 0.5),
                azar.entre(0.0, 1.0),
            );
            let rumbo = (tangente.extend(0.0) + desvio).normalize_or(Vec3::Y);
            let edad = avance * VIDA_DE_CHISPA;
            let lugar =
                base + rumbo * RAPIDEZ_DE_CHISPA * edad - Vec3::Y * CAIDA_DE_CHISPA * edad * edad;
            lienzo.brillar(
                Resplandor::redondo(lugar, 0.4, NARANJA_DE_CHISPA)
                    .alargado(rumbo * 0.9)
                    .atenuado(1.0 - avance),
            );
        }
    }
}

fn componer_enredaderas(engranaje: &Engranaje, tiempo: f32, lienzo: &mut impl Lienzo) {
    let forma = engranaje.forma();
    let mut ramaje = Ramaje::default();
    let trazado = Trazado {
        tramos: 16,
        grosor: 1.9,
        punta: 0.35,
        hojas_cada: 2,
        largo_de_hoja: 3.8,
        crecimiento: 1.0,
        tiempo,
        brillo_de_la_punta: 0.0,
    };
    for numero in 0..ENREDADERAS_EN_LA_LLANTA {
        let inicio = 0.9 + numero as f32 / ENREDADERAS_EN_LA_LLANTA as f32 * TAU * 0.72;
        let fase = numero as f32 * 1.3;
        let camino = |avance: f32| {
            let angulo = inicio + avance * 1.3;
            let radio = RADIO_DEL_ENGRANAJE - 1.5 + (avance * TAU * 2.0 + fase).sin() * 2.2;
            let hondura = DELANTE_DEL_DISCO + (avance * TAU * 3.0 + fase).sin() * VAIVEN;
            forma.transform_point3((Vec2::from_angle(angulo) * radio).extend(hondura))
        };
        trazar(camino, &trazado, &mut ramaje);
    }
    for angulo in ENREDADERAS_EN_LOS_RAYOS {
        let camino = |avance: f32| {
            let radio = 6.0 + avance * 16.0;
            let hondura = DELANTE_DEL_DISCO + (avance * TAU * 2.5 + angulo).sin() * VAIVEN;
            forma
                .transform_point3((Vec2::from_angle(angulo + avance * 0.2) * radio).extend(hondura))
        };
        trazar(camino, &trazado, &mut ramaje);
    }
    for tallo in ramaje.tallos {
        lienzo.poner(Parte::Tallo, tallo, Resalte::NEUTRO);
    }
    for nudo in ramaje.nudos {
        lienzo.poner(Parte::Nudo, nudo, Resalte::NEUTRO);
    }
    for hoja in ramaje.hojas {
        lienzo.poner(Parte::Follaje, hoja, Resalte::NEUTRO);
    }
    let centro = engranaje.centro();
    for tercio in 0..3 {
        let angulo = tercio as f32 * TAU / 3.0 + 0.5;
        let lugar = centro + (Vec2::from_angle(angulo) * RADIO_DEL_ENGRANAJE * 0.7).extend(2.5);
        lienzo.brillar(Resplandor::redondo(lugar, 7.0, COLOR_DE_LA_ENREDADERA).atenuado(0.6));
    }
}

#[cfg(test)]
mod pruebas {
    use glam::{Mat4, Vec3};

    use super::componer_engranaje;
    use crate::juego::incursion::engranaje::Engranaje;
    use crate::juego::incursion::modelos_del_interior::{Lienzo, Parte};
    use crate::juego::trampa::Trampa;
    use crate::motor::{Resalte, Resplandor};

    #[derive(Default)]
    struct Cuenta {
        tallos: usize,
        hojas: usize,
        resplandores: usize,
    }

    impl Lienzo for Cuenta {
        fn poner(&mut self, parte: Parte, _forma: Mat4, _resalte: Resalte) {
            self.tallos += usize::from(parte == Parte::Tallo);
            self.hojas += usize::from(parte == Parte::Follaje);
        }

        fn brillar(&mut self, _resplandor: Resplandor) {
            self.resplandores += 1;
        }
    }

    #[test]
    fn girando_echa_chispas_y_trabado_se_cubre_de_enredaderas() {
        let mut engranaje = Engranaje::nuevo(-80.0, 0.0, 1.0);
        let mut girando = Cuenta::default();
        componer_engranaje(&engranaje, 1.0, false, &mut girando);
        assert_eq!(girando.tallos, 0);
        let trampa = Trampa {
            centro: Vec3::new(0.0, 0.0, -80.0),
            radio: 24.0,
        };
        assert!(engranaje.trabar_si(Some(trampa)));
        let mut trabado = Cuenta::default();
        componer_engranaje(&engranaje, 1.0, false, &mut trabado);
        assert!(trabado.tallos >= 7 * 16);
        assert!(trabado.hojas > 20);
        assert!(girando.resplandores > trabado.resplandores);
    }
}
