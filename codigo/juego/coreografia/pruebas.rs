use glam::Vec2;

use super::distancia_a_la_caja;
use super::{
    DISTANCIA_MINIMA_DE_PASADA, EN_FILA, EN_HELICE, EN_TIJERA, EN_V, Lado, Maniobra, Vuelo,
};
use crate::juego::desgranadoras::Desgranadoras;
use crate::juego::empacadoras::Empacadoras;
use crate::juego::enjambre::{Acoso, Enjambre, Escuadra};
use crate::juego::pacas::Pacas;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::tolvas::Tolvas;

const CUADRO: f32 = 1.0 / 60.0;
const AVANCE: f32 = 70.0;
const LADOS: [Lado; 4] = [Lado::Izquierda, Lado::Derecha, Lado::Arriba, Lado::Abajo];

fn nave_en(tiempo: f32, quieta: bool) -> Vec2 {
    if quieta {
        return Vec2::new(4.0, -3.0);
    }
    Vec2::new(
        30.0 * (tiempo * 1.1).sin(),
        18.0 * (tiempo * 0.8 + 1.0).sin(),
    )
}

fn revisar_holgura<'a>(vuelos: impl Iterator<Item = &'a Vuelo>, nave: Vec2) {
    for vuelo in vuelos.filter(|vuelo| vuelo.esta_activo() && !vuelo.es_peligroso()) {
        let distancia =
            distancia_a_la_caja(nave.extend(0.0), vuelo.posicion(), vuelo.cuerpo().medio);
        assert!(
            distancia >= DISTANCIA_MINIMA_DE_PASADA - 1e-3,
            "pasa a {distancia} m de la nave en {:?}",
            vuelo.posicion()
        );
    }
}

fn todos_delante<'a>(vuelos: impl Iterator<Item = &'a Vuelo>) -> Option<bool> {
    let anclas: Vec<_> = vuelos.map(Vuelo::ancla_de_combate).collect();
    if anclas.is_empty() || anclas.iter().any(Option::is_none) {
        return None;
    }
    Some(anclas.iter().flatten().all(|ancla| ancla.z < -70.0))
}

#[test]
fn los_segadores_de_atras_nunca_rozan_la_nave_y_acaban_delante() {
    for (indice, lado) in LADOS.into_iter().enumerate() {
        for formacion in [EN_V, EN_FILA, EN_HELICE, EN_TIJERA] {
            for quieta in [true, false] {
                let mut enjambre = Enjambre::nuevo();
                let mut disparos = Proyectiles::nuevos(0.3, 2.0, 5.0);
                let maniobra = Maniobra::DesdeAtras {
                    lado,
                    junto_a_la_pared: indice == 0 && quieta,
                };
                let escuadra = Escuadra {
                    maniobra,
                    formacion,
                    armada: false,
                };
                enjambre.lanzar_escuadra(escuadra, nave_en(0.0, quieta));
                let mut delante = None;
                for cuadro in 0..(25.0 / CUADRO) as u32 {
                    let nave = nave_en(cuadro as f32 * CUADRO, quieta);
                    let acoso = Acoso {
                        objetivo: nave,
                        velocidad_de_avance: AVANCE,
                        disparos: &mut disparos,
                        hay_tregua: true,
                        trampa: None,
                    };
                    enjambre.actualizar(CUADRO, acoso);
                    revisar_holgura(enjambre.vuelos(), nave);
                    delante = todos_delante(enjambre.vuelos());
                    if delante.is_some() {
                        break;
                    }
                }
                assert_eq!(delante, Some(true), "{lado:?} {formacion:?}");
            }
        }
    }
}

#[test]
fn las_desgranadoras_y_las_empacadoras_adelantan_sin_rozar_y_vuelven_de_frente() {
    for lado in LADOS {
        for quieta in [true, false] {
            let mut desgranadoras = Desgranadoras::nuevas();
            let mut empacadoras = Empacadoras::nuevas();
            let mut pacas = Pacas::default();
            let mut disparos = Proyectiles::nuevos(0.3, 2.0, 5.0);
            desgranadoras.lanzar(lado, true, nave_en(0.0, quieta), false);
            empacadoras.lanzar(lado, nave_en(0.0, quieta), false);
            let (mut rapidas, mut lentas) = (None, None);
            for cuadro in 0..(30.0 / CUADRO) as u32 {
                let nave = nave_en(cuadro as f32 * CUADRO, quieta);
                if rapidas.is_none() {
                    desgranadoras.actualizar(CUADRO, AVANCE, nave, &mut disparos, None);
                    revisar_holgura(desgranadoras.vuelos(), nave);
                    rapidas = todos_delante(desgranadoras.vuelos());
                }
                if lentas.is_none() {
                    empacadoras.actualizar(CUADRO, AVANCE, nave, &mut pacas, None);
                    revisar_holgura(empacadoras.vuelos(), nave);
                    lentas = todos_delante(empacadoras.vuelos());
                }
            }
            assert_eq!(rapidas, Some(true), "desgranadoras por {lado:?}");
            assert_eq!(lentas, Some(true), "empacadora por {lado:?}");
        }
    }
}

#[test]
fn la_tolva_pasa_por_encima_sin_chocar_suelta_segadores_y_se_va() {
    for quieta in [true, false] {
        let mut tolvas = Tolvas::default();
        tolvas.lanzar(nave_en(0.0, quieta), 3);
        let mut sueltas = Vec::new();
        let mut sucesos = Vec::new();
        let mut paso_por_encima = false;
        for cuadro in 0..(30.0 / CUADRO) as u32 {
            let nave = nave_en(cuadro as f32 * CUADRO, quieta);
            tolvas.actualizar(CUADRO, nave, &mut sueltas, &mut sucesos);
            revisar_holgura(tolvas.vuelos(), nave);
            paso_por_encima |= tolvas
                .vuelos()
                .any(|vuelo| vuelo.posicion().z.abs() < 5.0 && vuelo.posicion().y > nave.y);
        }
        assert!(paso_por_encima);
        assert_eq!(sueltas.len(), 3);
        assert_eq!(tolvas.vuelos().count(), 0);
    }
}
