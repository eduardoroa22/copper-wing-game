use glam::{Mat4, Vec3};

use super::proyectiles::Impacto;
use super::silo::{Papel, Silo};
use super::trazado_de_silos::{DISPERSION_EN_PROFUNDIDAD, trazar_tramo};
use crate::utilidades::Azar;

pub const PRESUPUESTO_DE_SILOS: usize = 48;
const LARGO_DEL_TRAMO: f32 = 52.0;
const ENTRADA: f32 = -600.0;
const LIMITE_TRASERO: f32 = 20.0;
const ZONA_DESPEJADA_AL_INICIO: f32 = 140.0;
const PARTE_PARA_MURALLAS: f32 = 0.9;
const PARTE_PARA_DECORADOS: f32 = 0.75;
const SEMILLA: u32 = 2026;

pub struct CampoDeSilos {
    silos: Vec<Silo>,
    azar: Azar,
    presupuesto: usize,
    frente: f32,
    tramos: u32,
}

impl CampoDeSilos {
    pub fn nuevo() -> Self {
        Self::con_presupuesto(PRESUPUESTO_DE_SILOS)
    }

    pub fn con_presupuesto(presupuesto: usize) -> Self {
        let mut campo = Self {
            silos: Vec::with_capacity(presupuesto),
            azar: Azar::nuevo(SEMILLA),
            presupuesto,
            frente: -ZONA_DESPEJADA_AL_INICIO - DISPERSION_EN_PROFUNDIDAD + LARGO_DEL_TRAMO,
            tramos: 0,
        };
        campo.llenar_hasta_la_entrada();
        campo
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.presupuesto = presupuesto_para(densidad);
        while self.silos.len() > self.presupuesto {
            let Some(indice) = self.indice_prescindible() else {
                break;
            };
            self.silos.swap_remove(indice);
        }
    }

    fn indice_prescindible(&self) -> Option<usize> {
        self.silos
            .iter()
            .enumerate()
            .min_by(|(_, uno), (_, otro)| {
                rango_de(uno.papel)
                    .cmp(&rango_de(otro.papel))
                    .then(uno.posicion.z.total_cmp(&otro.posicion.z))
            })
            .map(|(indice, _)| indice)
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, delta: f32) {
        self.dejar_pasar(velocidad_de_avance, delta);
        self.frente += velocidad_de_avance * delta;
        self.llenar_hasta_la_entrada();
    }

    pub fn dejar_pasar(&mut self, velocidad_de_avance: f32, delta: f32) {
        for silo in &mut self.silos {
            silo.avanzar(velocidad_de_avance, delta);
        }
        self.silos.retain(|silo| silo.posicion.z <= LIMITE_TRASERO);
    }

    pub fn vaciar(&mut self) {
        self.silos.clear();
    }

    pub fn chocar_con(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let silo = self
            .silos
            .iter_mut()
            .find(|silo| !silo.fue_golpeado && silo.toca(punto, radio))?;
        let alejamiento = punto - silo.punto_mas_cercano(punto);
        silo.salir_despedido(-alejamiento);
        Some(alejamiento)
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Impacto> {
        let indice = self.silos.iter().position(|silo| silo.toca(punto, radio))?;
        let silo = &mut self.silos[indice];
        silo.aguante = silo.aguante.saturating_sub(1);
        let fue_destruido = silo.aguante == 0;
        let lugar = if fue_destruido { silo.posicion } else { punto };
        if fue_destruido {
            self.silos.swap_remove(indice);
        }
        Some(Impacto {
            lugar,
            fue_destruido,
        })
    }

    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.silos.iter().map(Silo::transformacion)
    }

    fn llenar_hasta_la_entrada(&mut self) {
        while self.frente - LARGO_DEL_TRAMO >= ENTRADA {
            self.frente -= LARGO_DEL_TRAMO;
            let tramo = trazar_tramo(&mut self.azar, self.tramos, self.frente);
            self.tramos += 1;
            for silo in tramo {
                if self.silos.len() < self.limite_para(silo.papel) {
                    self.silos.push(silo);
                }
            }
        }
    }

    fn limite_para(&self, papel: Papel) -> usize {
        let parte = match papel {
            Papel::Obstaculo => 1.0,
            Papel::Muralla => PARTE_PARA_MURALLAS,
            Papel::Decorado => PARTE_PARA_DECORADOS,
        };
        (self.presupuesto as f32 * parte).round() as usize
    }
}

fn presupuesto_para(densidad: f32) -> usize {
    (PRESUPUESTO_DE_SILOS as f32 * densidad.clamp(0.0, 1.0)).round() as usize
}

fn rango_de(papel: Papel) -> u8 {
    match papel {
        Papel::Decorado => 0,
        Papel::Muralla => 1,
        Papel::Obstaculo => 2,
    }
}

#[cfg(test)]
mod pruebas {
    use super::{CampoDeSilos, LIMITE_TRASERO, PRESUPUESTO_DE_SILOS, ZONA_DESPEJADA_AL_INICIO};
    use crate::juego::silo::Papel;
    use glam::Vec3;

    #[test]
    fn la_partida_empieza_con_el_frente_despejado() {
        let campo = CampoDeSilos::nuevo();
        for silo in &campo.silos {
            assert!(silo.posicion.z <= -ZONA_DESPEJADA_AL_INICIO);
        }
    }

    #[test]
    fn los_silos_se_reciclan_al_quedar_atras() {
        let mut campo = CampoDeSilos::nuevo();
        for _ in 0..2000 {
            campo.actualizar(60.0, 1.0 / 30.0);
        }
        for silo in &campo.silos {
            assert!(silo.posicion.z <= LIMITE_TRASERO);
        }
    }

    #[test]
    fn el_pasillo_queda_despejado_y_se_respeta_el_presupuesto() {
        for presupuesto in [PRESUPUESTO_DE_SILOS, 20] {
            let mut campo = CampoDeSilos::con_presupuesto(presupuesto);
            let mut obstaculos = 0;
            for _ in 0..1800 {
                campo.actualizar(70.0, 1.0 / 30.0);
                assert!(campo.silos.len() <= presupuesto);
                let en_el_pasillo = campo
                    .silos
                    .iter()
                    .filter(|silo| silo.posicion.x.abs() < 30.0 && silo.posicion.y.abs() < 18.0);
                assert!(en_el_pasillo.clone().count() <= 8);
                assert!(
                    en_el_pasillo
                        .clone()
                        .all(|silo| silo.papel == Papel::Obstaculo)
                );
                obstaculos += en_el_pasillo
                    .filter(|silo| silo.papel == Papel::Obstaculo && silo.posicion.z > -1.0)
                    .count();
            }
            assert!(obstaculos > 0);
        }
    }

    #[test]
    fn un_silo_golpeado_no_vuelve_a_chocar() {
        let mut campo = CampoDeSilos::nuevo();
        let lugar = campo.silos[0].posicion;
        assert!(campo.chocar_con(lugar + Vec3::X * 0.1, 1.0).is_some());
        assert!(campo.silos[0].fue_golpeado);
        let otra_vez = campo.silos[0].toca(lugar, 1.0) && !campo.silos[0].fue_golpeado;
        assert!(!otra_vez);
    }

    #[test]
    fn tres_disparos_rompen_un_silo() {
        let mut campo = CampoDeSilos::nuevo();
        let lugar = campo.silos[0].posicion;
        let primero = campo
            .recibir_disparo(lugar, 0.2)
            .map(|impacto| impacto.fue_destruido);
        let segundo = campo
            .recibir_disparo(lugar, 0.2)
            .map(|impacto| impacto.fue_destruido);
        let tercero = campo
            .recibir_disparo(lugar, 0.2)
            .map(|impacto| impacto.fue_destruido);
        assert_eq!(
            (primero, segundo, tercero),
            (Some(false), Some(false), Some(true))
        );
        assert_ne!(campo.silos[0].posicion, lugar);
    }

    #[test]
    fn la_densidad_quita_y_devuelve_silos() {
        let mut campo = CampoDeSilos::nuevo();
        let obstaculos = |campo: &CampoDeSilos| {
            campo
                .silos
                .iter()
                .filter(|silo| silo.papel == Papel::Obstaculo)
                .count()
        };
        let obstaculos_al_principio = obstaculos(&campo);
        campo.ajustar_densidad(0.5);
        assert!(campo.silos.len() <= PRESUPUESTO_DE_SILOS / 2);
        assert_eq!(obstaculos(&campo), obstaculos_al_principio);
        for silo in &campo.silos {
            assert!(silo.posicion.z <= -ZONA_DESPEJADA_AL_INICIO);
        }
        campo.ajustar_densidad(1.0);
        let mut mayor = 0;
        for _ in 0..600 {
            campo.actualizar(70.0, 1.0 / 30.0);
            mayor = mayor.max(campo.silos.len());
        }
        assert!(mayor > PRESUPUESTO_DE_SILOS / 2);
        assert!(mayor <= PRESUPUESTO_DE_SILOS);
    }

    #[test]
    fn lejos_de_los_silos_no_hay_choque() {
        let mut campo = CampoDeSilos::nuevo();
        assert!(campo.chocar_con(Vec3::new(0.0, 500.0, 0.0), 1.0).is_none());
    }
}
