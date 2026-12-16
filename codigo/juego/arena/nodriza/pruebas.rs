use glam::{Mat4, Vec3};

use super::casco::{CENTRO, COMPUERTAS, EJES, OJOS, TAMANIO, al_mundo, resbalar_por_el_casco};
use super::conducta::{Fase, Nodriza};
use crate::juego::arena::cazadores::Cazadores;
use crate::juego::arena::marco::Marco;
use crate::juego::arena::presa::Presa;
use crate::juego::cosechadora::BOCA_DEL_MODELO;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;
use crate::utilidades::Azar;

const CUADRO: f32 = 1.0 / 60.0;

struct Asedio {
    nodriza: Nodriza,
    cazadores: Cazadores,
    disparos: Proyectiles,
    azar: Azar,
    trampa: Option<Trampa>,
    sucesos: Vec<Suceso>,
}

impl Asedio {
    fn nuevo() -> Self {
        Self {
            nodriza: Nodriza::default(),
            cazadores: Cazadores::default(),
            disparos: Proyectiles::nuevos(0.4, 2.0, 60.0),
            azar: Azar::nuevo(3),
            trampa: None,
            sucesos: Vec::new(),
        }
    }

    fn volar(&mut self, segundos: f32, marco: Marco) {
        for _ in 0..(segundos / CUADRO) as u32 {
            let mut presa = Presa {
                marco: &marco,
                lugar: marco.lugar,
                velocidad: Vec3::ZERO,
                trampa: self.trampa,
                disparos: &mut self.disparos,
                hay_tregua: false,
                hace_sacacorchos: false,
            };
            self.nodriza.actualizar(
                &mut presa,
                &mut self.cazadores,
                &mut self.azar,
                CUADRO,
                &mut self.sucesos,
            );
        }
    }

    fn romper(&mut self, lugares: &[Vec3]) -> Vec<Suceso> {
        let mut rotos = Vec::new();
        for lugar in lugares {
            for _ in 0..40 {
                let suceso = self.nodriza.recibir_disparo(al_mundo(*lugar), 0.5);
                if !matches!(suceso, Some(Suceso::ImpactoEnJefe)) {
                    rotos.extend(suceso);
                    break;
                }
            }
        }
        rotos
    }

    fn con_el_tambor_al_descubierto() -> Self {
        Self {
            nodriza: Nodriza::con_el_tambor_al_descubierto(),
            ..Self::nuevo()
        }
    }

    fn veces(&self, suceso: Suceso) -> usize {
        self.sucesos.iter().filter(|otro| **otro == suceso).count()
    }
}

#[test]
fn los_ojos_avisan_antes_de_disparar_y_las_compuertas_sueltan_segadores() {
    let mut asedio = Asedio::nuevo();
    while asedio.veces(Suceso::OjoApunta) == 0 {
        asedio.volar(CUADRO * 1.5, Marco::default());
    }
    asedio.volar(1.0, Marco::default());
    assert_eq!(asedio.disparos.transformaciones().count(), 0);
    asedio.volar(0.6, Marco::default());
    assert_eq!(asedio.disparos.transformaciones().count(), 3);
    assert!(asedio.cazadores.cuantos() >= 2);
}

#[test]
fn al_caer_las_cuatro_defensas_queda_el_tambor_y_sus_dos_ejes_abren_la_boca() {
    let mut asedio = Asedio::nuevo();
    assert_eq!(asedio.nodriza.puntos_debiles().len(), 4);
    assert_eq!(asedio.nodriza.vida_restante(), 1.0);
    let rotos = asedio.romper(&[OJOS[0], COMPUERTAS[1], OJOS[1], COMPUERTAS[0]]);
    assert_eq!(rotos.last(), Some(&Suceso::TamborAlDescubierto));
    assert_eq!(asedio.nodriza.fase(), Fase::Tambor);
    assert_eq!(asedio.nodriza.puntos_debiles().len(), 2);
    asedio.romper(&[EJES[0]]);
    assert!(!asedio.nodriza.abrio_la_boca());
    asedio.romper(&[EJES[1]]);
    assert!(asedio.nodriza.abrio_la_boca());
    assert_eq!(asedio.nodriza.vida_restante(), 0.0);
    assert!(asedio.nodriza.puntos_debiles().is_empty());
}

#[test]
fn el_tambor_gira_dispara_y_rebota_los_tiros() {
    let mut asedio = Asedio::con_el_tambor_al_descubierto();
    let centro = Vec3::new(0.0, -0.0335, 0.5);
    let rebote = asedio.nodriza.recibir_disparo(al_mundo(centro), 0.5);
    assert_eq!(rebote, Some(Suceso::CascoBlindado));
    let antes = asedio.nodriza.giro_del_tambor;
    asedio.volar(3.0, Marco::default());
    assert!(asedio.nodriza.giro_del_tambor > antes + 6.0);
    assert_eq!(asedio.disparos.transformaciones().count(), 3);
}

#[test]
fn una_bomba_semilla_frena_el_tambor_cuatro_segundos() {
    let mut asedio = Asedio::con_el_tambor_al_descubierto();
    asedio.trampa = Some(Trampa {
        centro: al_mundo(EJES[0]),
        radio: 24.0,
    });
    asedio.volar(0.1, Marco::default());
    assert_eq!(asedio.veces(Suceso::TamborFrenado), 1);
    let frenado = asedio.nodriza.giro_del_tambor;
    asedio.trampa = None;
    asedio.volar(3.7, Marco::default());
    assert_eq!(asedio.nodriza.giro_del_tambor, frenado);
    assert_eq!(asedio.disparos.transformaciones().count(), 0);
    asedio.volar(1.0, Marco::default());
    assert!(asedio.nodriza.giro_del_tambor > frenado);
}

#[test]
fn la_boca_llega_hasta_la_nave_sin_saltos() {
    let mut asedio = Asedio::con_el_tambor_al_descubierto();
    let marco = Marco {
        lugar: Vec3::new(40.0, 25.0, -60.0),
        guiniada: 2.1,
        cabeceo: 0.2,
    };
    let boca = |forma: Mat4| forma.transform_point3(BOCA_DEL_MODELO);
    let mut antes = boca(asedio.nodriza.formas(&marco).casco);
    asedio.romper(&EJES);
    let mut mayor: f32 = 0.0;
    for _ in 0..600 {
        asedio.volar(CUADRO * 1.5, marco);
        let ahora = boca(asedio.nodriza.formas(&marco).casco);
        mayor = mayor.max(ahora.distance(antes));
        antes = ahora;
    }
    assert!(mayor < 5.0, "{mayor}");
    assert!(antes.distance(Vec3::new(0.0, -3.7, -12.0)) < 0.5, "{antes}");
}

#[test]
fn la_nave_resbala_por_el_casco_sin_entrar() {
    let frente = CENTRO.z + TAMANIO * 0.5;
    let empujada = resbalar_por_el_casco(Vec3::new(5.0, 20.0, frente - 4.0));
    assert!(empujada.z > frente + 10.0 && empujada.x == 5.0);
    let costado = resbalar_por_el_casco(Vec3::new(62.0, 20.0, frente - 90.0));
    assert!(costado.x > 64.0 && costado.z == frente - 90.0);
    let lejos = Vec3::new(0.0, 20.0, 0.0);
    assert_eq!(resbalar_por_el_casco(lejos), lejos);
}
