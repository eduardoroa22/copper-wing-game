use glam::Vec3;

use super::direccion::Arena;
use crate::juego::amenazas::Baja;
use crate::juego::sucesos::Suceso;

impl Arena {
    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let marco = *self.pilotaje.marco();
        let en_el_mundo = marco.al_mundo(punto);
        let baja = self
            .cazadores
            .derribar_en(en_el_mundo, radio)
            .map(|lugar| Baja {
                lugar,
                suceso: Suceso::SegadorDerribado,
            })
            .or_else(|| self.vigias.recibir_disparo(en_el_mundo, radio))
            .or_else(|| {
                let impacto = self.terreno.recibir_disparo(en_el_mundo, radio)?;
                let suceso = if impacto.fue_destruido {
                    Suceso::SiloRoto
                } else {
                    Suceso::ImpactoEnSilo
                };
                Some(Baja {
                    lugar: impacto.lugar,
                    suceso,
                })
            })?;
        Some(Baja {
            lugar: marco.a_la_nave(baja.lugar),
            suceso: baja.suceso,
        })
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let marco = *self.pilotaje.marco();
        let en_el_mundo = marco.al_mundo(lugar);
        self.cazadores
            .derribar_en(en_el_mundo, radio)
            .or_else(|| self.vigias.choca_con(en_el_mundo, radio))
            .map(|lugar| marco.a_la_nave(lugar))
    }

    pub fn chocar_con_un_silo(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let marco = *self.pilotaje.marco();
        self.terreno
            .chocar_con(marco.al_mundo(lugar), radio)
            .map(|alejamiento| marco.girar_a_la_nave(alejamiento))
    }
}
