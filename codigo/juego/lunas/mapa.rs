use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use super::orbitas::{Estrellas, orbita_de};
use super::vista::{CENTRO_DEL_GIGANTE, RADIO_DEL_GIGANTE};
use super::{Cuaderno, Estado, Luna};
use crate::motor::{Entrada, Tecla};
use crate::utilidades::avance_entre;

const TECLAS_ATRAS: [Tecla; 4] = [Tecla::KeyA, Tecla::ArrowLeft, Tecla::KeyS, Tecla::ArrowDown];
const TECLAS_ADELANTE: [Tecla; 4] = [Tecla::KeyD, Tecla::ArrowRight, Tecla::KeyW, Tecla::ArrowUp];
const TECLAS_PARA_VOLAR: [Tecla; 2] = [Tecla::Enter, Tecla::Space];
const TECLA_DE_LA_HISTORIA: Tecla = Tecla::KeyC;
const DURACION_DEL_VIAJE: f32 = 1.1;
pub(super) const DURACION_DE_LA_SALIDA: f32 = 0.9;
const INICIO_DE_LA_SENIAL: f32 = 0.7;
const LLEGADA_DE_LA_SENIAL: f32 = 2.2;
const APAGADO_DE_LA_SENIAL: f32 = 1.4;
const TAMANIO_DE_COBRE: f32 = 3.1;
const RUMBO_EN_REPOSO: Vec3 = Vec3::new(0.85, -0.05, 0.55);
const ARCO_DEL_VIAJE: Vec3 = Vec3::new(0.0, 1.2, 3.0);
const INSTANTE: f32 = 0.02;
const PASO_A_TODA_MARCHA: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Destino {
    Volar(Luna),
    Historia(Luna),
    Portada,
}

pub struct Mapa {
    pub(super) tiempo: f32,
    pub(super) elegida: Luna,
    pub(super) salida: Option<f32>,
    pub(super) estrellas: Estrellas,
    desde: Luna,
    viaje: f32,
    novedad: Option<(Luna, f32)>,
}

impl Mapa {
    pub fn nuevo() -> Self {
        Self {
            tiempo: 0.0,
            elegida: Luna::Verdeluz,
            desde: Luna::Verdeluz,
            viaje: DURACION_DEL_VIAJE,
            salida: None,
            novedad: None,
            estrellas: Estrellas::sembrar(CENTRO_DEL_GIGANTE, RADIO_DEL_GIGANTE),
        }
    }

    pub fn abrir(&mut self, recien_abierta: Option<Luna>) {
        self.salida = None;
        self.viaje = DURACION_DEL_VIAJE;
        self.novedad = recien_abierta.map(|luna| (luna, 0.0));
        if let Some(previa) = recien_abierta.and_then(Luna::previa) {
            self.elegida = previa;
            self.desde = previa;
        }
    }

    pub fn actualizar(
        &mut self,
        entrada: &Entrada,
        cuaderno: &Cuaderno,
        delta: f32,
    ) -> Option<Destino> {
        self.tiempo += delta;
        self.viaje = (self.viaje + delta).min(DURACION_DEL_VIAJE);
        if let Some(segundos) = &mut self.salida {
            *segundos += delta;
            return (*segundos >= DURACION_DE_LA_SALIDA).then_some(Destino::Volar(self.elegida));
        }
        self.seguir_la_novedad(delta);
        let pulsada = |teclas: &[Tecla]| teclas.iter().any(|tecla| entrada.fue_pulsada(*tecla));
        if entrada.fue_pulsada(Tecla::Escape) {
            return Some(Destino::Portada);
        }
        if pulsada(&TECLAS_ADELANTE) {
            self.elegir(self.elegida.vecina_en_el_mapa(1));
        } else if pulsada(&TECLAS_ATRAS) {
            self.elegir(self.elegida.vecina_en_el_mapa(-1));
        }
        if cuaderno.estado(self.elegida) != Estado::Abierta {
            return None;
        }
        if self.elegida.tiene_historia() && entrada.fue_pulsada(TECLA_DE_LA_HISTORIA) {
            return Some(Destino::Historia(self.elegida));
        }
        if pulsada(&TECLAS_PARA_VOLAR) {
            self.salida = Some(0.0);
        }
        None
    }

    fn seguir_la_novedad(&mut self, delta: f32) {
        let Some((luna, antes)) = self.novedad else {
            return;
        };
        let ahora = antes + delta;
        let sigue = ahora < LLEGADA_DE_LA_SENIAL + APAGADO_DE_LA_SENIAL;
        self.novedad = sigue.then_some((luna, ahora));
        if (antes..ahora).contains(&LLEGADA_DE_LA_SENIAL) {
            self.elegir(luna);
        }
    }

    fn elegir(&mut self, luna: Luna) {
        if luna != self.elegida {
            self.desde = self.elegida;
            self.elegida = luna;
            self.viaje = 0.0;
        }
    }

    pub(super) fn senial_hacia(&self, luna: Luna) -> f32 {
        match self.novedad {
            Some((nueva, segundos)) if nueva == luna => {
                avance_entre(segundos, INICIO_DE_LA_SENIAL, LLEGADA_DE_LA_SENIAL)
            }
            _ => 1.0,
        }
    }

    pub(super) fn destello_de(&self, luna: Luna) -> f32 {
        match self.novedad {
            Some((nueva, segundos)) if nueva == luna && segundos >= LLEGADA_DE_LA_SENIAL => {
                1.0 - (segundos - LLEGADA_DE_LA_SENIAL) / APAGADO_DE_LA_SENIAL
            }
            _ => 0.0,
        }
    }

    pub(super) fn estado_visible(&self, luna: Luna, cuaderno: &Cuaderno) -> Estado {
        if self.senial_hacia(luna) < 1.0 {
            Estado::SinSenial
        } else {
            cuaderno.estado(luna)
        }
    }

    pub(super) fn esta_en_marcha(&self) -> bool {
        self.viaje < DURACION_DEL_VIAJE || self.salida.is_some()
    }

    fn lugar_en_ruta(&self, segundos: f32) -> Vec3 {
        let avance = avance_entre(segundos, 0.0, DURACION_DEL_VIAJE);
        let origen = orbita_de(self.desde).puesto_de_cobre();
        let fin = orbita_de(self.elegida).puesto_de_cobre();
        origen.lerp(fin, avance) + ARCO_DEL_VIAJE * (avance * PI).sin()
    }

    pub(super) fn forma_de_cobre(&self) -> Mat4 {
        let mut lugar = self.lugar_en_ruta(self.viaje);
        let paso =
            self.lugar_en_ruta(self.viaje + INSTANTE) - self.lugar_en_ruta(self.viaje - INSTANTE);
        let marcha = (paso.length() / PASO_A_TODA_MARCHA).min(1.0);
        let reposo = RUMBO_EN_REPOSO.normalize();
        let mut frente = reposo.lerp(paso.normalize_or(reposo), marcha);
        let mut tamanio = TAMANIO_DE_COBRE;
        if let Some(segundos) = self.salida {
            let centro = orbita_de(self.elegida).lugar;
            let avance = avance_entre(segundos, 0.0, DURACION_DE_LA_SALIDA);
            frente = frente.lerp((centro - lugar).normalize_or(reposo), avance.sqrt());
            lugar = lugar.lerp(centro, avance * avance);
            tamanio *= 1.0 - 0.8 * avance;
        }
        let frente = frente.normalize_or(Vec3::X);
        let flotacion = Vec3::Y * (self.tiempo * 1.5).sin() * 0.12;
        Mat4::from_translation(lugar + flotacion)
            * Mat4::from_rotation_y(frente.x.atan2(frente.z))
            * Mat4::from_rotation_x(-frente.y.asin())
            * Mat4::from_rotation_z((self.tiempo * 0.9).sin() * 0.12)
            * Mat4::from_scale(Vec3::splat(tamanio))
    }
}
