use std::f32::consts::PI;

use glam::{Vec2, Vec3};

use super::morro::Morro;
use crate::motor::Camara;
use crate::utilidades::factor_de_suavizado;

pub const FONDO_VISIBLE: f32 = 3.0;

const SEGUIMIENTO: f32 = 0.6;
const RETRASO_MAXIMO: Vec2 = Vec2::new(2.5, 2.5);
const MEZCLA_DE_LA_MIRA: f32 = 0.3;
const ADELANTO: f32 = 0.25;
const VELOCIDAD_ADELANTADA_MAXIMA: f32 = 22.0;
const ALABEO_MAXIMO: f32 = 4.0 * PI / 180.0;
const RAPIDEZ_DE_SEGUIMIENTO: f32 = 3.2;
const DISTANCIA: f32 = 9.0;
const ALTURA: f32 = 2.0;
const DISTANCIA_DE_MIRA: f32 = 30.0;
const CAMPO_VISUAL_EN_GRADOS: f32 = 60.0;
const MARGEN_INFERIOR_EN_GRADOS: f32 = 10.5;
const CAMPO_VISUAL_EXTRA_DEL_TURBO: f32 = 16.0;
const FUERZA_DE_SACUDIDA: f32 = 0.7;
const RAPIDEZ_DE_CALMA: f32 = 3.5;
const RITMO_DE_SACUDIDA: Vec2 = Vec2::new(61.0, 47.0);
pub const CAMPO_VISUAL_MINIMO: f32 = 54.0;
pub const CAMPO_VISUAL_MAXIMO: f32 = 84.0;
const CAMBIO_MAXIMO_DEL_CAMPO: f32 = 24.0;

#[derive(Default)]
pub struct Persecucion {
    centro: Vec2,
    mirada: Vec2,
    alabeo: f32,
    sacudida: f32,
    tiempo: f32,
    campo_extra: f32,
    campo_extra_deseado: f32,
}

impl Persecucion {
    pub fn actualizar(
        &mut self,
        lugar_de_la_nave: Vec2,
        velocidad_de_la_nave: Vec2,
        morro: Morro,
        delta: f32,
    ) {
        self.tiempo += delta;
        let avance = factor_de_suavizado(RAPIDEZ_DE_SEGUIMIENTO, delta);
        let adelanto =
            velocidad_de_la_nave.clamp_length_max(VELOCIDAD_ADELANTADA_MAXIMA) * ADELANTO;
        let centro_deseado = lugar_de_la_nave - retraso_de_la_camara(lugar_de_la_nave) + adelanto;
        self.centro = self.centro.lerp(centro_deseado, avance);
        let marco = lugar_de_la_nave + morro.desvio_por_metro() * DISTANCIA_DE_MIRA;
        let mut mirada_deseada = (marco - self.centro) * MEZCLA_DE_LA_MIRA;
        mirada_deseada.y = mirada_deseada.y.min(altura_maxima_de_la_mirada(
            lugar_de_la_nave.y - self.centro.y,
        ));
        self.mirada = self.mirada.lerp(mirada_deseada, avance);
        let alabeo_deseado = -morro.giro_relativo().x * ALABEO_MAXIMO;
        self.alabeo += (alabeo_deseado - self.alabeo) * avance;
        self.sacudida -= self.sacudida * factor_de_suavizado(RAPIDEZ_DE_CALMA, delta);
        let paso = CAMBIO_MAXIMO_DEL_CAMPO * delta;
        let falta = self.campo_extra_deseado - self.campo_extra;
        self.campo_extra += falta.clamp(-paso, paso);
    }

    pub fn recentrar(&mut self, paso: Vec2) {
        self.centro -= paso;
    }

    pub fn fijar_campo_extra(&mut self, grados: f32) {
        self.campo_extra_deseado = grados;
    }

    pub fn sacudir(&mut self, fuerza: f32) {
        self.sacudida = self.sacudida.max(fuerza);
    }

    pub fn centro(&self) -> Vec2 {
        self.centro
    }

    pub fn tiempo(&self) -> f32 {
        self.tiempo
    }

    pub fn camara(&self, turbo: f32) -> Camara {
        let temblor = Vec2::new(
            (self.tiempo * RITMO_DE_SACUDIDA.x).sin(),
            (self.tiempo * RITMO_DE_SACUDIDA.y).cos(),
        ) * self.sacudida
            * FUERZA_DE_SACUDIDA;
        let centro = (self.centro + temblor).extend(0.0);
        let campo_visual =
            (CAMPO_VISUAL_EN_GRADOS + CAMPO_VISUAL_EXTRA_DEL_TURBO * turbo + self.campo_extra)
                .clamp(CAMPO_VISUAL_MINIMO, CAMPO_VISUAL_MAXIMO);
        Camara {
            posicion: centro + Vec3::new(0.0, ALTURA, DISTANCIA),
            objetivo: centro + self.mirada.extend(-DISTANCIA_DE_MIRA),
            campo_visual: campo_visual.to_radians(),
            plano_cercano: 0.2,
            plano_lejano: 1200.0,
            alabeo: self.alabeo,
        }
    }
}

fn altura_maxima_de_la_mirada(altura_de_la_nave: f32) -> f32 {
    let angulo_de_la_nave = ((altura_de_la_nave - ALTURA) / DISTANCIA).atan();
    let angulo_permitido = angulo_de_la_nave + MARGEN_INFERIOR_EN_GRADOS.to_radians();
    ALTURA + (DISTANCIA + DISTANCIA_DE_MIRA) * angulo_permitido.tan()
}

fn retraso_de_la_camara(lugar_de_la_nave: Vec2) -> Vec2 {
    let libre = lugar_de_la_nave * (1.0 - SEGUIMIENTO) / RETRASO_MAXIMO;
    Vec2::new(libre.x.tanh(), libre.y.tanh()) * RETRASO_MAXIMO
}

#[cfg(test)]
#[path = "pruebas_de_persecucion.rs"]
mod pruebas;
