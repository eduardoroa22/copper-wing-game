use std::f32::consts::PI;

use glam::Vec3;

use super::marcha::{Marcha, Plan};
use crate::juego::amenazas::{Baja, Blanco};
use crate::juego::minas::Minas;
use crate::juego::piezas::{
    DURACION_DEL_DESTELLO, Pieza, Piezas, apagar_destello, fuerza_del_destello,
};
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::{Trampa, atrapa};
use crate::motor::Resplandor;

pub const VIDA: u32 = 26;
const TAMANIO: f32 = 25.0;
const RADIO: f32 = 9.0;
const PLAN: Plan = Plan {
    puesto: -165.0,
    permanencia: 17.0,
    amplitud: 13.0,
    ritmo: 0.7,
    calado: 4.6,
    base: -0.9,
};
const CARRILES: [f32; 4] = [-0.2, -0.07, 0.07, 0.2];
const SENSOR: Vec3 = Vec3::new(0.0, 0.465, 0.27);
const ALTO_DE_LA_RAMPA: f32 = 0.4;
const BAJADA_DE_LA_RAMPA: f32 = 0.24;
const FONDO_DE_LA_RAMPA: f32 = 0.45;
const LUZ_DE_LAS_MINAS: [f32; 4] = [1.3, 0.14, 0.05, 0.3];
const ESPERA_ENTRE_HILERAS: f32 = 2.5;
const PRIMERA_ESPERA: f32 = 0.6;
const COLUMNAS: [f32; 5] = [-26.0, -13.0, 0.0, 13.0, 26.0];
const DISTANCIA_A_LA_RAMPA: f32 = 13.0;
const BAJA: f32 = 4.5;
const MEDIA: f32 = 13.0;
const ALTA: f32 = 22.0;

const SURCOS: [[&[f32]; 5]; 4] = [
    [&[BAJA], &[BAJA], &[], &[BAJA], &[BAJA]],
    [&[BAJA, MEDIA], &[], &[BAJA, MEDIA], &[BAJA, MEDIA], &[]],
    [&[MEDIA], &[BAJA], &[MEDIA], &[BAJA], &[MEDIA]],
    [&[], &[MEDIA, ALTA], &[BAJA, MEDIA], &[MEDIA, ALTA], &[]],
];

pub struct Trasplantadora {
    marcha: Marcha,
    vida: u32,
    destello: f32,
    espera: f32,
    hilera: usize,
}

impl Trasplantadora {
    pub fn nueva(centro: f32, nivel: f32) -> Self {
        Self {
            marcha: Marcha::nueva(PLAN, centro.clamp(-8.0, 8.0), nivel),
            vida: VIDA,
            destello: 0.0,
            espera: PRIMERA_ESPERA,
            hilera: 0,
        }
    }

    pub fn actualizar(
        &mut self,
        nivel: f32,
        delta: f32,
        trampa: Option<Trampa>,
        minas: &mut Minas,
    ) -> bool {
        apagar_destello(&mut self.destello, delta);
        if atrapa(trampa, self.marcha.lugar()) {
            return false;
        }
        self.marcha.actualizar(nivel, delta);
        if !self.marcha.trabaja() {
            return false;
        }
        self.espera -= delta;
        let siembra = self.espera <= 0.0;
        if siembra {
            self.espera = ESPERA_ENTRE_HILERAS;
            self.plantar(nivel, minas);
        }
        siembra
    }

    fn plantar(&mut self, nivel: f32, minas: &mut Minas) {
        let surco = SURCOS[self.hilera % SURCOS.len()];
        let lejania = self.marcha.lugar().z + DISTANCIA_A_LA_RAMPA;
        for (columna, alturas) in COLUMNAS.into_iter().zip(surco) {
            for altura in alturas {
                minas.plantar(Vec3::new(columna, nivel + altura, lejania), nivel);
            }
        }
        self.hilera += 1;
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Baja> {
        if self.marcha.lugar().distance(punto) > RADIO + radio {
            return None;
        }
        self.vida = self.vida.saturating_sub(1);
        self.destello = DURACION_DEL_DESTELLO;
        Some(if self.esta_rota() {
            Baja {
                lugar: self.marcha.lugar(),
                suceso: Suceso::TrasplantadoraDerribada,
            }
        } else {
            Baja {
                lugar: punto,
                suceso: Suceso::ImpactoEnEnemigo,
            }
        })
    }

    pub fn esta_rota(&self) -> bool {
        self.vida == 0
    }

    pub fn termino(&self) -> bool {
        self.esta_rota() || self.marcha.ya_no_esta()
    }

    pub fn blanco(&self) -> Blanco {
        Blanco {
            centro: self.marcha.lugar(),
            velocidad: self.marcha.velocidad(),
            radio: RADIO,
        }
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        piezas.push((
            Pieza::Trasplantadora,
            self.marcha.forma(TAMANIO, PI),
            fuerza_del_destello(self.destello),
        ));
    }

    pub fn luces(&self) -> impl Iterator<Item = Resplandor> {
        let forma = self.marcha.forma(TAMANIO, PI);
        let carga = 1.0 - (self.espera / ESPERA_ENTRE_HILERAS).clamp(0.0, 1.0);
        let en_la_rampa = CARRILES.into_iter().map(move |carril| {
            let bajada = carga * carga;
            let lugar = Vec3::new(
                carril,
                ALTO_DE_LA_RAMPA - BAJADA_DE_LA_RAMPA * bajada,
                0.08 - FONDO_DE_LA_RAMPA * bajada,
            );
            Resplandor::redondo(forma.transform_point3(lugar), 1.5, LUZ_DE_LAS_MINAS)
        });
        let sensor = Resplandor::redondo(forma.transform_point3(SENSOR), 2.0, LUZ_DE_LAS_MINAS);
        en_la_rampa.chain([sensor])
    }

    #[cfg(test)]
    pub fn huecos_por_surco() -> impl Iterator<Item = usize> {
        SURCOS
            .iter()
            .map(|surco| surco.iter().filter(|alturas| alturas.is_empty()).count())
    }
}
