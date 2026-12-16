use glam::Vec2;

use super::{Arrozal, NIVEL_DEL_AGUA};
use crate::juego::nave::{Nave, RADIO_DE_CHOQUE};
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const AVANCE: f32 = 70.0;

struct Vuelo {
    arrozal: Arrozal,
    nave: Nave,
    sucesos: Vec<Suceso>,
    choques: u32,
}

impl Vuelo {
    fn nuevo() -> Self {
        Self {
            arrozal: Arrozal::default(),
            nave: Nave::default(),
            sucesos: Vec::new(),
            choques: 0,
        }
    }

    fn volar(&mut self, direccion: Vec2, segundos: f32) {
        for _ in 0..(segundos / CUADRO) as u32 {
            self.nave.actualizar(direccion, Vec2::ZERO, CUADRO);
            self.arrozal
                .actualizar(&mut self.nave, AVANCE, CUADRO, &mut self.sucesos);
            let lugar = self.nave.posicion();
            if self
                .arrozal
                .tomar_el_choque(lugar, RADIO_DE_CHOQUE)
                .is_some()
            {
                self.choques += 1;
            }
        }
    }
}

#[test]
fn caer_en_picado_duele_una_vez_y_despues_la_nave_salta_como_una_piedra() {
    let mut vuelo = Vuelo::nuevo();
    vuelo.volar(Vec2::NEG_Y, 4.0);
    assert_eq!(vuelo.choques, 1);
    let saltos = vuelo
        .sucesos
        .iter()
        .filter(|suceso| **suceso == Suceso::AguaGolpeada)
        .count();
    assert!((2..5).contains(&saltos), "{saltos}");
    assert!(vuelo.nave.posicion().y > NIVEL_DEL_AGUA);
}

#[test]
fn bajar_con_cuidado_enfria_y_levanta_espuma_sin_golpes() {
    let mut vuelo = Vuelo::nuevo();
    assert_eq!(vuelo.arrozal.factor_de_enfriamiento(), 1.0);
    vuelo.volar(Vec2::NEG_Y * 0.6, 2.5);
    assert_eq!(vuelo.choques, 0);
    assert!(vuelo.arrozal.factor_de_enfriamiento() > 2.0);
    assert!(vuelo.arrozal.espuma.cantidad_de_gotas() > 20);
    assert!(vuelo.sucesos.contains(&Suceso::AguaRozada));
}

#[test]
fn el_roce_se_calma_al_seguir_a_ras_y_calla_al_subir() {
    let mut vuelo = Vuelo::nuevo();
    let mut mayor = 0.0f32;
    for _ in 0..18 {
        vuelo.volar(Vec2::NEG_Y * 0.6, 0.1);
        mayor = mayor.max(vuelo.arrozal.fuerza_del_roce());
    }
    vuelo.volar(Vec2::NEG_Y * 0.6, 4.0);
    let en_calma = vuelo.arrozal.fuerza_del_roce();
    assert!(en_calma > 0.3 && en_calma < mayor, "{en_calma} {mayor}");
    vuelo.volar(Vec2::Y, 2.0);
    assert_eq!(vuelo.arrozal.fuerza_del_roce(), 0.0);
}

#[test]
fn volando_alto_no_hay_frio_ni_postes() {
    let mut vuelo = Vuelo::nuevo();
    vuelo.volar(Vec2::ZERO, 20.0);
    assert_eq!(vuelo.arrozal.factor_de_enfriamiento(), 1.0);
    assert_eq!(vuelo.choques, 0);
    assert!(vuelo.sucesos.is_empty());
}

#[test]
fn un_poste_golpea_solo_a_quien_vuela_bajo_frente_a_el() {
    let mut vuelo = Vuelo::nuevo();
    vuelo.volar(Vec2::ZERO, 1.0);
    let postes = &mut vuelo.arrozal.postes;
    let poste = postes.mas_cercano().unwrap_or_default();
    let mut golpes = [0, 0, 0];
    let casos = [
        Vec2::new(poste.x, NIVEL_DEL_AGUA + 4.0),
        Vec2::new(poste.x, 0.0),
        Vec2::new(poste.x + 9.0, NIVEL_DEL_AGUA + 4.0),
    ];
    for _ in 0..((-poste.y + 3.0) / (AVANCE * CUADRO)) as u32 {
        postes.actualizar(Vec2::new(0.0, 15.0), AVANCE, CUADRO, true);
        for (numero, caso) in casos.iter().enumerate().rev() {
            golpes[numero] += u32::from(postes.chocar_con(*caso, RADIO_DE_CHOQUE).is_some());
        }
    }
    assert_eq!(golpes[0], 1);
    assert_eq!(golpes[1], 0);
    assert_eq!(golpes[2], 0);
}
