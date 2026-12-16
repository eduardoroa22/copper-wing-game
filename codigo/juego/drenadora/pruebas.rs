use glam::{Vec2, Vec3};

use super::{Drenadora, Fase, PasoDeDrenadora};
use crate::juego::arrozal::NIVEL_DEL_AGUA;
use crate::juego::nave::{LIMITE_DEL_CAMPO, RADIO_DE_CHOQUE};
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;

const CUADRO: f32 = 1.0 / 60.0;

struct Pelea {
    drenadora: Drenadora,
    disparos: Proyectiles,
    sucesos: Vec<Suceso>,
    trampa: Option<Trampa>,
    golpes: u32,
}

impl Pelea {
    fn desde(fase: Fase) -> Self {
        Self {
            drenadora: Drenadora::desde(fase),
            disparos: Proyectiles::nuevos(0.45, 2.6, 5.0),
            sucesos: Vec::new(),
            trampa: None,
            golpes: 0,
        }
    }

    fn pasar(&mut self, nave: Vec2, segundos: f32) {
        for _ in 0..(segundos / CUADRO) as u32 {
            let nivel = NIVEL_DEL_AGUA - self.drenadora.metros_bebidos();
            self.drenadora.actualizar(PasoDeDrenadora {
                delta: CUADRO,
                nave,
                nivel,
                trampa: self.trampa,
                hay_tregua: false,
                disparos: &mut self.disparos,
                sucesos: &mut self.sucesos,
            });
            let choque = self.drenadora.chocar_con(nave, RADIO_DE_CHOQUE, nivel);
            self.golpes += u32::from(choque.is_some());
        }
    }

    fn romper_lo_visible(&mut self) {
        for _ in 0..120 {
            let blanco = self.drenadora.blancos().first().map(|blanco| blanco.centro);
            let Some(centro) = blanco else {
                return;
            };
            if let Some(baja) = self.drenadora.recibir_disparo(centro, 0.5) {
                self.sucesos.push(baja.suceso);
            }
        }
    }

    fn cuantos(&self, buscado: Suceso) -> usize {
        self.sucesos
            .iter()
            .filter(|suceso| **suceso == buscado)
            .count()
    }
}

#[test]
fn la_pelea_va_de_las_mangueras_a_las_patas_y_al_deposito() {
    let mut pelea = Pelea::desde(Fase::Llegada);
    pelea.pasar(Vec2::ZERO, 6.6);
    assert_eq!(pelea.drenadora.fase(), Fase::Mangueras);
    assert_eq!(pelea.drenadora.blancos().len(), 3);
    assert_eq!(pelea.drenadora.metros_bebidos(), 0.0);
    pelea.romper_lo_visible();
    assert_eq!(pelea.cuantos(Suceso::MangueraRota), 3);
    pelea.pasar(Vec2::ZERO, 5.0);
    assert_eq!(pelea.drenadora.fase(), Fase::Patas);
    assert!(pelea.drenadora.metros_bebidos() > 5.0);
    pelea.romper_lo_visible();
    assert_eq!(pelea.cuantos(Suceso::RodillaRota), 4);
    pelea.pasar(Vec2::ZERO, 5.0);
    assert_eq!(pelea.drenadora.fase(), Fase::Deposito);
    assert!(pelea.drenadora.metros_bebidos() > 20.0);
}

#[test]
fn el_deposito_solo_cede_con_la_valvula_trabada_y_al_reventar_vuelve_el_agua() {
    let mut pelea = Pelea::desde(Fase::Caida);
    pelea.pasar(Vec2::ZERO, 4.0);
    pelea.romper_lo_visible();
    assert_eq!(pelea.cuantos(Suceso::VisorRoto), 0);
    assert!(pelea.cuantos(Suceso::CascoBlindado) > 0);
    pelea.trampa = Some(Trampa {
        centro: Vec3::new(0.0, -20.0, -62.0),
        radio: 24.0,
    });
    pelea.pasar(Vec2::ZERO, 10.5);
    assert_eq!(pelea.cuantos(Suceso::ValvulaTrabada), 1);
    pelea.romper_lo_visible();
    assert_eq!(pelea.cuantos(Suceso::VisorRoto), 3);
    pelea.golpes = 0;
    pelea.pasar(Vec2::new(0.0, LIMITE_DEL_CAMPO.y - 2.0), 10.0);
    assert_eq!(pelea.golpes, 0);
    assert_eq!(pelea.cuantos(Suceso::DrenadoraVencida), 1);
    assert_eq!(pelea.drenadora.metros_bebidos(), 0.0);
    assert_eq!(pelea.drenadora.vida(), 0.0);
}

#[test]
fn la_ola_final_golpea_una_vez_a_quien_no_sube() {
    let mut pelea = Pelea::desde(Fase::Ola);
    pelea.drenadora.olas.levantar_la_grande(-116.0, 4.0);
    pelea.pasar(Vec2::new(0.0, -12.0), 5.0);
    assert_eq!(pelea.golpes, 1);
}

#[test]
fn bajo_la_drenadora_hay_un_pasillo_seguro_pegado_al_agua() {
    let mut pelea = Pelea::desde(Fase::SeLevanta);
    let nave = Vec2::new(0.0, -12.0);
    pelea.pasar(nave, 4.1);
    pelea.golpes = 0;
    pelea.drenadora.patas.borrar_las_marcas();
    let mut minimo = f32::MAX;
    for _ in 0..(22.0 / CUADRO) as u32 {
        pelea.pasar(nave, CUADRO * 1.01);
        pelea.drenadora.patas.borrar_las_marcas();
        let cuerpo = pelea.drenadora.postura.lugar;
        if cuerpo.z.abs() < 30.0 {
            minimo = minimo.min(cuerpo.y - 18.0);
        }
    }
    assert!(minimo > 4.0, "{minimo}");
    assert_eq!(pelea.golpes, 0);
    assert!(pelea.cuantos(Suceso::PisadaColosal) > 8);
}

#[test]
fn si_la_nave_cae_se_repite_la_fase_y_no_la_pelea_entera() {
    assert_eq!(
        Drenadora::desde(Fase::Patas).fase_para_repetir(),
        Fase::SeLevanta
    );
    assert_eq!(
        Drenadora::desde(Fase::Deposito).fase_para_repetir(),
        Fase::Caida
    );
    assert_eq!(
        Drenadora::desde(Fase::Mangueras).fase_para_repetir(),
        Fase::Llegada
    );
}
