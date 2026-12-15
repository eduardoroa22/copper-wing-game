use glam::Vec3;

use super::direccion::Arena;
use crate::juego::amenazas::Baja;
use crate::juego::sucesos::Suceso;

const FONDO_DEL_CHOQUE: f32 = 10.0;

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
            .or_else(|| self.acosadoras.recibir_disparo(en_el_mundo, radio))
            .or_else(|| self.acorazadas.recibir_disparo(en_el_mundo, radio))
            .or_else(|| self.golpear_al_jefe(en_el_mundo, radio))
            .or_else(|| self.vigias.recibir_disparo(en_el_mundo, radio))
            .or_else(|| self.golpear_a_la_nodriza(en_el_mundo, radio))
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
            })
            .or_else(|| self.detener_en_la_tierra(en_el_mundo))?;
        Some(Baja {
            lugar: marco.a_la_nave(baja.lugar),
            suceso: baja.suceso,
        })
    }

    fn golpear_al_jefe(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        let jefe = self.jefe.as_mut()?;
        let suceso = jefe.recibir_disparo(punto, radio)?;
        let lugar = if suceso == Suceso::JefeDerribado {
            let lugar = jefe.lugar();
            self.jefe = None;
            lugar
        } else {
            punto
        };
        Some(Baja { lugar, suceso })
    }

    pub fn embestir(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let marco = *self.pilotaje.marco();
        let en_el_mundo = marco.al_mundo(lugar);
        self.cazadores
            .derribar_en(en_el_mundo, radio)
            .or_else(|| {
                let jefe = self.jefe.as_ref()?;
                jefe.toca(en_el_mundo, radio).then(|| jefe.lugar())
            })
            .or_else(|| self.vigias.choca_con(en_el_mundo, radio))
            .or_else(|| self.acosadoras.embestir(en_el_mundo, radio))
            .or_else(|| self.acorazadas.choca_con(en_el_mundo, radio))
            .or_else(|| {
                let choca = self.nodriza.as_ref()?.choca(en_el_mundo, radio);
                choca.then_some(en_el_mundo + Vec3::NEG_Z * FONDO_DEL_CHOQUE)
            })
            .map(|lugar| marco.a_la_nave(lugar))
    }

    pub fn anotar_embestida_acertada(&mut self) {
        if let Some(jefe) = &mut self.jefe {
            jefe.anotar_embestida_acertada();
        }
    }

    pub fn chocar_con_un_silo(&mut self, lugar: Vec3, radio: f32) -> Option<Vec3> {
        let marco = *self.pilotaje.marco();
        self.terreno
            .chocar_con(marco.al_mundo(lugar), radio)
            .map(|alejamiento| marco.girar_a_la_nave(alejamiento))
    }
}
