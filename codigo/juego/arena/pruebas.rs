use glam::{Vec2, Vec3};

use super::direccion::{Arena, Fase, PasoDeArena};
use super::pilotaje::Orden;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const GOLPES_DE_SOBRA: u32 = 600;

struct Campo {
    arena: Arena,
    disparos: Proyectiles,
    sucesos: Vec<Suceso>,
}

impl Campo {
    fn nuevo() -> Self {
        Self {
            arena: Arena::en_la_entrada(),
            disparos: Proyectiles::nuevos(0.4, 2.0, 5.0),
            sucesos: Vec::new(),
        }
    }

    fn avanzar(&mut self, direccion: Vec2) -> bool {
        let velocidad = 70.0 * self.arena.factor_de_avance();
        let traslado = self.arena.pilotar(&Orden {
            direccion,
            velocidad,
            posicion: Vec2::ZERO,
            delta: CUADRO,
        });
        self.disparos.anclar_al_mundo(&traslado);
        self.disparos.actualizar(CUADRO);
        self.arena.actualizar(PasoDeArena {
            delta: CUADRO,
            posicion: Vec2::ZERO,
            velocidad,
            trampa: None,
            disparos: &mut self.disparos,
            hay_tregua: false,
            sucesos: &mut self.sucesos,
        })
    }

    fn volar(&mut self, segundos: f32, direccion: Vec2) {
        for _ in 0..(segundos / CUADRO) as u32 {
            self.avanzar(direccion);
        }
    }

    fn arrasar(&mut self) {
        let blancos = self.arena.blancos();
        for blanco in blancos {
            for _ in 0..GOLPES_DE_SOBRA {
                if self.arena.recibir_disparo(blanco.centro, 0.5).is_none() {
                    break;
                }
            }
        }
    }
}

#[test]
fn la_nave_entra_frena_y_llegan_las_oleadas() {
    let mut campo = Campo::nuevo();
    assert_eq!(campo.arena.fase(), Fase::Aproximacion);
    let vigias = campo.arena.blancos().len();
    campo.volar(4.0, Vec2::ZERO);
    assert_eq!(campo.arena.fase(), Fase::Combate);
    assert!(campo.sucesos.contains(&Suceso::ArenaAbierta));
    assert_eq!(campo.arena.blancos().len(), vigias + 5);
}

#[test]
fn los_segadores_se_acercan_y_disparan_solo_desde_delante() {
    let mut campo = Campo::nuevo();
    let mut tiros = 0;
    let mut mas_cerca = f32::MAX;
    for _ in 0..(40.0 / CUADRO) as u32 {
        let antes = campo.disparos.transformaciones().count();
        campo.avanzar(Vec2::new(0.5, 0.0));
        let ahora: Vec<Vec3> = campo
            .disparos
            .transformaciones()
            .map(|forma| forma.w_axis.truncate())
            .collect();
        if ahora.len() > antes {
            tiros += 1;
        }
        assert!(ahora.iter().all(|lugar| lugar.z <= 3.0));
        for blanco in campo.arena.blancos() {
            mas_cerca = mas_cerca.min(blanco.centro.length());
        }
    }
    assert!(tiros >= 4, "{tiros}");
    assert!(mas_cerca < 70.0, "{mas_cerca}");
}

#[test]
fn al_despejar_el_campo_se_alinea_vuelve_al_riel_y_termina() {
    let mut campo = Campo::nuevo();
    let mut termino = false;
    for cuadro in 0..(120.0 / CUADRO) as u32 {
        if cuadro % 30 == 0 {
            campo.arrasar();
        }
        let direccion = Vec2::new(0.6, 0.3);
        if campo.avanzar(direccion) {
            termino = true;
            break;
        }
    }
    assert!(termino);
    assert!(campo.arena.volvio_al_riel());
    let nave = campo.arena.pilotaje.marco().lugar;
    assert!(campo.arena.terreno.mas_alta_en_el_paso(nave) < -20.0);
    for suceso in [Suceso::ArenaDespejada, Suceso::ArenaCerrada] {
        let veces = campo.sucesos.iter().filter(|otro| **otro == suceso).count();
        assert_eq!(veces, 1, "{suceso:?}");
    }
}

#[test]
fn el_radar_muestra_a_todos_y_marca_uno_solo() {
    let mut campo = Campo::nuevo();
    assert!(campo.arena.radar(None).is_none());
    campo.volar(6.0, Vec2::ZERO);
    let radar = campo.arena.radar(None).expect("el radar esta encendido");
    assert_eq!(radar.contactos.len(), campo.arena.blancos().len());
    let prioritarios = radar.contactos.iter().filter(|uno| uno.es_prioritario);
    assert_eq!(prioritarios.count(), 1);
    assert!(
        radar
            .contactos
            .iter()
            .all(|uno| uno.lugar.length() <= 1.001)
    );
}

#[test]
fn el_perimetro_avisa_una_vez_por_salida() {
    let mut campo = Campo::nuevo();
    for _ in 0..(16.0 / CUADRO) as u32 {
        campo.avanzar(Vec2::ZERO);
    }
    let avisos = campo
        .sucesos
        .iter()
        .filter(|suceso| **suceso == Suceso::PerimetroAvisa)
        .count();
    assert_eq!(avisos, 1);
}
