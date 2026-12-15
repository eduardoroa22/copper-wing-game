use glam::Vec3;

use super::direccion::Arena;
use super::marco::Traslado;
use super::nodriza::resbalar_por_el_casco;
use super::pilotaje::Orden;
use super::{acorazadas, acosadoras};
use crate::juego::amenazas::Baja;
use crate::juego::sucesos::Suceso;

const RADIO_DE_LA_NAVE: f32 = 3.0;
const RADIO_DEL_CAZADOR: f32 = 3.0;
const CHOQUE_DE_FRENTE: f32 = 0.5;
const PAUSA_ENTRE_CHOQUES: f32 = 0.8;

#[derive(Default)]
pub struct Contacto {
    desde_el_ultimo: f32,
    golpe: Option<Vec3>,
}

impl Arena {
    pub fn pilotar(&mut self, orden: &Orden) -> Traslado {
        let antes = *self.pilotaje.marco();
        let mut traslado = self.pilotaje.avanzar(orden);
        self.contacto.desde_el_ultimo += orden.delta;
        let nave = orden.posicion - traslado.recentrado();
        let en_el_mundo = self.pilotaje.marco().al_mundo(nave.extend(0.0));
        let (del_casco, de_la_tierra) = self.empujes(en_el_mundo);
        let empuje = del_casco + de_la_tierra;
        if empuje != Vec3::ZERO {
            if de_la_tierra != Vec3::ZERO {
                self.anotar_el_contacto(de_la_tierra);
            }
            self.pilotaje.apartar(empuje, orden.delta);
            traslado = self
                .pilotaje
                .marco()
                .traslado_desde(&antes, traslado.recentrado());
        }
        self.velocidad = orden.velocidad;
        self.polen.trasladar(&traslado);
        traslado
    }

    pub fn tomar_el_choque(&mut self) -> Option<Vec3> {
        self.contacto.golpe.take()
    }

    pub fn es_tierra(&self, punto: Vec3) -> bool {
        let en_el_mundo = self.pilotaje.marco().al_mundo(punto);
        self.terreno.salida_de_la_tierra(en_el_mundo, 0.0).is_some()
    }

    pub(super) fn detener_en_la_tierra(&self, en_el_mundo: Vec3) -> Option<Baja> {
        self.terreno
            .salida_de_la_tierra(en_el_mundo, 0.0)
            .map(|_| Baja {
                lugar: en_el_mundo,
                suceso: Suceso::TiroEnTierra,
            })
    }

    pub(super) fn apartar_a_los_cazadores(&mut self) {
        let terreno = &self.terreno;
        self.cazadores
            .apartar(|lugar| terreno.salida_de_la_tierra(lugar, RADIO_DEL_CAZADOR));
        self.acosadoras
            .apartar(|lugar| terreno.salida_de_la_tierra(lugar, acosadoras::RADIO));
        self.acorazadas
            .apartar(|lugar| terreno.salida_de_la_tierra(lugar, acorazadas::RADIO));
    }

    fn empujes(&self, nave: Vec3) -> (Vec3, Vec3) {
        if self.volvio_al_riel() {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let cerrada = self
            .nodriza
            .as_ref()
            .is_some_and(|nodriza| !nodriza.abrio_la_boca());
        let libre_del_casco = if cerrada {
            resbalar_por_el_casco(nave)
        } else {
            nave
        };
        let de_la_tierra = self
            .terreno
            .salida_de_la_tierra(libre_del_casco, RADIO_DE_LA_NAVE)
            .unwrap_or_default();
        (libre_del_casco - nave, de_la_tierra)
    }

    fn anotar_el_contacto(&mut self, empuje: Vec3) {
        let marco = self.pilotaje.marco();
        let normal = empuje.normalize_or(Vec3::Y);
        let de_frente = -marco.rumbo().dot(normal) > CHOQUE_DE_FRENTE;
        if de_frente && self.contacto.desde_el_ultimo > PAUSA_ENTRE_CHOQUES {
            self.contacto.golpe = Some(marco.girar_a_la_nave(normal));
        }
        self.contacto.desde_el_ultimo = 0.0;
    }
}
