use glam::{Mat4, Vec3};

use super::escenario::variante_del_modulo;
use super::modelos::Modelos;
use super::simulacion::Simulacion;
use super::tunel::Foco;
use crate::motor::{Escena, Resplandor};

const FOCOS_POR_OLA: f32 = 6.0;
const FOCOS_POR_SEGUNDO: f32 = 15.0;
const ANCHO_DE_LA_OLA: f32 = 1.6;
const FUERZA_PARA_ENCENDER: f32 = 0.35;
const LARGO_DEL_FOCO: f32 = 5.0;
const RELIEVE_DEL_FOCO: f32 = 1.7;
const RADIO_DEL_HALO: f32 = 2.6;
const COLOR_DEL_HALO: [f32; 4] = [0.12, 0.85, 0.76, 0.0];

pub fn componer_los_silos(simulacion: &Simulacion, modelos: &Modelos, escena: &mut Escena) {
    if simulacion.incursion.en_interior() {
        return;
    }
    for (numero, forma) in simulacion.tunel.modulos() {
        let variante = variante_del_modulo(numero);
        escena.agregar(modelos.escenario.modulos_de_silo[variante], forma);
    }
    let tiempo = simulacion.persecucion.tiempo();
    for foco in simulacion.tunel.focos() {
        let fuerza = fuerza_de_la_ola(foco.numero, tiempo);
        let encendido = fuerza > FUERZA_PARA_ENCENDER;
        let modelo = if encendido {
            modelos.luz_de_riego
        } else {
            modelos.luz_apagada
        };
        escena.agregar(modelo, forma_del_foco(&foco));
        if encendido {
            escena.agregar_resplandor(
                Resplandor::redondo(lugar_visible(&foco), RADIO_DEL_HALO, COLOR_DEL_HALO)
                    .alargado(Vec3::Z * LARGO_DEL_FOCO * 0.5)
                    .atenuado(fuerza),
            );
        }
    }
}

fn lugar_visible(foco: &Foco) -> Vec3 {
    let hacia_adentro = foco.lugar.truncate().normalize_or_zero() * RELIEVE_DEL_FOCO;
    foco.lugar - hacia_adentro.extend(0.0)
}

fn forma_del_foco(foco: &Foco) -> Mat4 {
    let tamanio = Vec3::new(foco.tamanio, foco.tamanio, LARGO_DEL_FOCO);
    Mat4::from_translation(lugar_visible(foco)) * Mat4::from_scale(tamanio)
}

fn fuerza_de_la_ola(numero: u32, tiempo: f32) -> f32 {
    let distancia = (numero as f32 - tiempo * FOCOS_POR_SEGUNDO).rem_euclid(FOCOS_POR_OLA);
    let al_frente = distancia.min(FOCOS_POR_OLA - distancia);
    (1.0 - al_frente / ANCHO_DE_LA_OLA).max(0.0)
}

#[cfg(test)]
mod pruebas {
    use super::{FUERZA_PARA_ENCENDER, fuerza_de_la_ola};

    const CUADRO: f32 = 1.0 / 60.0;

    fn encendido(numero: u32, cuadro: u32) -> bool {
        fuerza_de_la_ola(numero, cuadro as f32 * CUADRO) > FUERZA_PARA_ENCENDER
    }

    #[test]
    fn ningun_foco_se_enciende_mas_de_tres_veces_por_segundo() {
        for numero in 0..12 {
            let encendidos = (1..=60)
                .filter(|cuadro| encendido(numero, *cuadro) && !encendido(numero, cuadro - 1))
                .count();
            assert!((1..=3).contains(&encendidos));
        }
    }

    #[test]
    fn la_ola_corre_hacia_los_anillos_nuevos() {
        let cresta = |tiempo: f32| {
            (20..26)
                .max_by(|uno, otro| {
                    fuerza_de_la_ola(*uno, tiempo).total_cmp(&fuerza_de_la_ola(*otro, tiempo))
                })
                .unwrap_or(0)
        };
        assert!(cresta(1.6 + 1.0 / 15.0) > cresta(1.6));
    }
}
