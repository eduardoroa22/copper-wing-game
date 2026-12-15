use glam::{Mat4, Quat, Vec2, Vec3};

use super::direccion::Arena;
use super::nodriza::Nodriza;
use super::trillador::Trillador;
use super::vigias::RADIO_DEL_VIGIA;
use crate::juego::amenazas::Blanco;
use crate::juego::enjambre::CUERPO_DEL_SEGADOR;
use crate::juego::piezas::Piezas;
use crate::motor::{Ambiente, Camara, Cielo, Contacto, Radar, Resplandor};

const ALCANCE_DEL_RADAR: f32 = 400.0;
const ALABEO_DE_LA_CAMARA: f32 = 0.16;
const TOLERANCIA_DEL_FIJADO: f32 = 4.0;

impl Arena {
    pub fn blancos(&self) -> Vec<Blanco> {
        let marco = self.pilotaje.marco();
        let propia = marco.rumbo() * self.velocidad;
        let cazadores = self
            .cazadores
            .movimientos()
            .map(|(lugar, velocidad)| (lugar, velocidad, CUERPO_DEL_SEGADOR.radio));
        let vigias = self
            .vigias
            .cabezas()
            .map(|cabeza| (cabeza, Vec3::ZERO, RADIO_DEL_VIGIA));
        let jefe = self.jefe.iter().map(Trillador::blanco);
        let debiles = self
            .nodriza
            .iter()
            .flat_map(Nodriza::puntos_debiles)
            .map(|debil| (debil.lugar, Vec3::ZERO, debil.radio));
        cazadores
            .chain(jefe)
            .chain(vigias)
            .chain(self.flotilla())
            .chain(debiles)
            .map(|(lugar, velocidad, radio)| Blanco {
                centro: marco.a_la_nave(lugar),
                velocidad: marco.girar_a_la_nave(velocidad - propia),
                radio,
            })
            .collect()
    }

    pub(super) fn flotilla(&self) -> impl Iterator<Item = (Vec3, Vec3, f32)> + '_ {
        self.acosadoras.blancos().chain(self.acorazadas.blancos())
    }

    pub fn piezas(&self) -> Piezas {
        let vista = self.pilotaje.marco().vista();
        let mut piezas = Piezas::new();
        self.terreno.agregar_piezas(&mut piezas);
        self.vigias.agregar_piezas(&mut piezas);
        self.acosadoras.agregar_piezas(&mut piezas);
        self.acorazadas.agregar_piezas(&mut piezas);
        for (_, forma, _) in &mut piezas {
            *forma = vista * *forma;
        }
        piezas
    }

    pub fn segadores(&self) -> impl Iterator<Item = Mat4> + '_ {
        let vista = self.pilotaje.marco().vista();
        self.cazadores
            .transformaciones()
            .map(move |forma| vista * forma)
    }

    pub fn silos(&self) -> impl Iterator<Item = Mat4> + '_ {
        let vista = self.pilotaje.marco().vista();
        self.terreno.silos().map(move |forma| vista * forma)
    }

    pub fn balizas(&self) -> impl Iterator<Item = Resplandor> + '_ {
        let marco = self.pilotaje.marco();
        let balizas = self.vigias.balizas().chain(self.acosadoras.balizas());
        balizas.map(|baliza| Resplandor {
            centro: marco.a_la_nave(baliza.centro),
            ..baliza
        })
    }

    pub fn polen(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.polen.brillos(self.velocidad, self.libertad())
    }

    pub fn aviso_trasero(&self) -> Option<Vec3> {
        let marco = self.pilotaje.marco();
        let embestida = self
            .jefe
            .iter()
            .filter(|jefe| jefe.furia() > 0.0)
            .map(Trillador::lugar)
            .find(|lugar| marco.rumbo().dot(*lugar - marco.lugar) < 0.0);
        if let Some(lugar) = embestida {
            return Some(marco.a_la_nave(lugar));
        }
        let acosadora = self
            .acosadoras
            .apuntando()
            .find(|lugar| marco.rumbo().dot(*lugar - marco.lugar) < 0.0);
        if let Some(lugar) = acosadora {
            return Some(marco.a_la_nave(lugar));
        }
        self.cazadores
            .acechando_por_detras(marco.lugar, marco.rumbo())
            .map(|lugar| marco.a_la_nave(lugar))
    }

    pub fn vista_del_horizonte(&self) -> Mat4 {
        Mat4::from_quat(self.pilotaje.marco().giro().inverse())
    }

    pub fn orientar(&self, ambiente: Ambiente) -> Ambiente {
        let marco = self.pilotaje.marco();
        let rezago = self.pilotaje.rezago();
        Ambiente {
            direccion_de_luz: marco.girar_a_la_nave(ambiente.direccion_de_luz),
            cielo: Cielo {
                guiniada: marco.guiniada + rezago.x,
                cabeceo: marco.cabeceo + rezago.y,
                alabeo: self.pilotaje.alabeo() * ALABEO_DE_LA_CAMARA,
            },
            ..ambiente
        }
    }

    pub fn mecer(&self, camara: Camara, nave: Vec3) -> Camara {
        let rezago = self.pilotaje.rezago();
        let giro = Quat::from_rotation_y(rezago.x) * Quat::from_rotation_x(rezago.y);
        Camara {
            posicion: nave + giro * (camara.posicion - nave),
            objetivo: nave + giro * (camara.objetivo - nave),
            alabeo: camara.alabeo + self.pilotaje.alabeo() * ALABEO_DE_LA_CAMARA,
            ..camara
        }
    }

    pub fn radar(&self, fijado: Option<Vec3>) -> Option<Radar> {
        let opacidad = self.libertad();
        if opacidad <= 0.0 {
            return None;
        }
        let marco = self.pilotaje.marco();
        let nivelar = Quat::from_rotation_y(-marco.guiniada);
        let en_el_disco = |lugar: Vec3| {
            let relativo = nivelar * (lugar - marco.lugar);
            Vec2::new(relativo.x, -relativo.z) / ALCANCE_DEL_RADAR
        };
        let prioridad = fijado
            .map(|lugar| marco.al_mundo(lugar))
            .or(self.prioridad.lugar());
        let es_prioritario = |lugar: Vec3| {
            prioridad.is_some_and(|prioridad| prioridad.distance(lugar) < TOLERANCIA_DEL_FIJADO)
        };
        let contacto = |lugar: Vec3, es_fijo: bool| Contacto {
            lugar: en_el_disco(lugar).clamp_length_max(1.0),
            es_fijo,
            es_prioritario: es_prioritario(lugar),
        };
        let contactos = self
            .cazadores
            .lugares()
            .map(|lugar| contacto(lugar, false))
            .chain(
                self.jefe
                    .iter()
                    .map(|jefe| contacto(jefe.blanco().0, false)),
            )
            .chain(self.flotilla().map(|(lugar, _, _)| contacto(lugar, false)))
            .chain(self.vigias.cabezas().map(|lugar| contacto(lugar, true)))
            .chain(
                self.nodriza
                    .iter()
                    .flat_map(Nodriza::puntos_debiles)
                    .map(|debil| contacto(debil.lugar, true)),
            )
            .collect();
        Some(Radar {
            contactos,
            centro_del_cerco: en_el_disco(self.pilotaje.centro_del_cerco()),
            radio_del_cerco: self.pilotaje.radio_del_cerco() / ALCANCE_DEL_RADAR,
            alerta: self.pilotaje.fuerza_del_cerco(),
            opacidad,
            tiempo: self.tiempo,
            prioridad: prioridad.map(|lugar| marco.a_la_nave(lugar)),
        })
    }
}
