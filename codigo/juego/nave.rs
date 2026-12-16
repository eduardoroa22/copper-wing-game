use std::f32::consts::PI;

use glam::{EulerRot, Mat4, Vec2, Vec3};

use super::maniobra::{Ejecucion, Maniobra};
use super::morro::Morro;
use super::paredes::Paredes;
use crate::utilidades::factor_de_suavizado;

pub const RADIO_DE_CHOQUE: f32 = 1.0;
pub const CASCO_COMPLETO: u32 = 5;

const VELOCIDAD_MAXIMA: f32 = 22.0;
const RAPIDEZ_DE_RESPUESTA: f32 = 4.5;
pub const LIMITE_DEL_CAMPO: Vec2 = Vec2::new(34.0, 20.0);
const MARGEN_DE_AVISO: f32 = 7.0;
const FUERZA_DE_RETORNO: f32 = 5.0;
const ALABEO_MAXIMO: f32 = 0.75;
const TAMANIO: f32 = 2.8;
const GIRO_DEL_MODELO: f32 = PI;
const RITMO_DE_FLOTACION: f32 = 2.0;
const ALTURA_DE_FLOTACION: f32 = 0.08;
const IMPULSO_DE_CHOQUE: f32 = 20.0;
const TIEMPO_INVULNERABLE: f32 = 1.6;
const VELOCIDAD_DE_DERRAPE: f32 = 58.0;
const DURACION_DEL_DERRAPE: f32 = 0.35;
const ALABEO_DEL_DERRAPE: f32 = 0.55;
const RITMO_DE_PULSO: f32 = 14.0;
const PULSO_MINIMO: f32 = 0.35;
const GRAVEDAD_DE_CAIDA: f32 = 26.0;
const GIRO_DE_CAIDA: f32 = 7.0;
const DURACION_DE_CAIDA: f32 = 2.4;

pub struct Nave {
    posicion: Vec2,
    velocidad: Vec2,
    tiempo_de_vuelo: f32,
    casco: u32,
    tiempo_invulnerable: f32,
    tiempo_de_caida: f32,
    tiempo_de_derrape: f32,
    sentido_del_derrape: f32,
    limite: Vec2,
    morro: Morro,
    maniobra: Option<Ejecucion>,
    inclinacion: f32,
}

impl Default for Nave {
    fn default() -> Self {
        Self {
            posicion: Vec2::ZERO,
            velocidad: Vec2::ZERO,
            tiempo_de_vuelo: 0.0,
            casco: CASCO_COMPLETO,
            tiempo_invulnerable: 0.0,
            tiempo_de_caida: 0.0,
            tiempo_de_derrape: 0.0,
            sentido_del_derrape: 0.0,
            limite: LIMITE_DEL_CAMPO,
            morro: Morro::default(),
            maniobra: None,
            inclinacion: 0.0,
        }
    }
}

impl Nave {
    pub fn actualizar(&mut self, direccion: Vec2, desvio_de_la_mira: Vec2, delta: f32) {
        self.tiempo_de_vuelo += delta;
        if self.esta_derribada() {
            self.morro.actualizar(Vec2::ZERO, Vec2::ZERO, delta);
            self.caer(delta);
            return;
        }
        self.morro.actualizar(direccion, desvio_de_la_mira, delta);
        let velocidad_deseada = direccion * VELOCIDAD_MAXIMA - self.exceso() * FUERZA_DE_RETORNO;
        let avance = factor_de_suavizado(RAPIDEZ_DE_RESPUESTA, delta);
        self.velocidad = self.velocidad.lerp(velocidad_deseada, avance);
        self.seguir_la_maniobra(delta);
        self.posicion += self.velocidad * delta;
        self.tiempo_invulnerable = (self.tiempo_invulnerable - delta).max(0.0);
        self.tiempo_de_derrape = (self.tiempo_de_derrape - delta).max(0.0);
    }

    pub fn fijar_limite(&mut self, limite: Vec2) {
        self.limite = limite;
    }

    pub fn inclinar(&mut self, inclinacion: f32) {
        self.inclinacion = inclinacion;
    }

    pub fn recentrar(&mut self, paso: Vec2) {
        self.posicion -= paso;
    }

    pub fn contener_entre(&mut self, paredes: Paredes) {
        if self.esta_derribada() {
            return;
        }
        let contenida = paredes.contener(self.posicion);
        let rebote = (contenida - self.posicion).normalize_or_zero();
        self.velocidad -= rebote * self.velocidad.dot(rebote).min(0.0);
        self.posicion = contenida;
    }

    pub fn rebotar_hacia_arriba(&mut self, altura: f32, impulso: f32) {
        self.posicion.y = self.posicion.y.max(altura);
        self.velocidad.y = impulso;
    }

    pub fn aplicar_deriva(&mut self, empuje: Vec2, delta: f32) {
        if !self.esta_derribada() {
            self.posicion += empuje * delta;
        }
    }

    pub fn derrapar(&mut self, sentido: f32) {
        self.velocidad.x = sentido * VELOCIDAD_DE_DERRAPE;
        self.sentido_del_derrape = sentido;
        self.tiempo_de_derrape = DURACION_DEL_DERRAPE;
    }

    pub fn maniobrar(&mut self, maniobra: Maniobra) -> bool {
        if self.esta_derribada() || self.maniobra.is_some() {
            return false;
        }
        if let Maniobra::Tirabuzon { sentido } = maniobra {
            self.derrapar(sentido);
        }
        if let Maniobra::Sacacorchos { sentido } = maniobra {
            self.sentido_del_derrape = sentido;
            self.tiempo_de_derrape = DURACION_DEL_DERRAPE;
        }
        self.maniobra = Some(Ejecucion::nueva(maniobra));
        true
    }

    pub fn maniobra(&self) -> Option<Maniobra> {
        self.maniobra.map(|ejecucion| ejecucion.maniobra())
    }

    pub fn desvia_los_tiros(&self) -> bool {
        self.maniobra
            .is_some_and(|ejecucion| ejecucion.desvia_los_tiros())
    }

    pub fn fijar_sensibilidad(&mut self, sensibilidad: f32) {
        self.morro.fijar_sensibilidad(sensibilidad);
    }

    pub fn esta_derrapando(&self) -> bool {
        self.tiempo_de_derrape > 0.0
    }

    pub fn recibir_golpe(&mut self, alejamiento: Vec2) -> bool {
        let esta_protegida = self.tiempo_invulnerable > 0.0 || self.esta_derrapando();
        if self.esta_derribada() || esta_protegida {
            return false;
        }
        self.casco -= 1;
        self.maniobra = None;
        self.velocidad = alejamiento.normalize_or(Vec2::Y) * IMPULSO_DE_CHOQUE;
        self.tiempo_invulnerable = TIEMPO_INVULNERABLE;
        true
    }

    pub fn reparar(&mut self) {
        if !self.esta_derribada() {
            self.casco = CASCO_COMPLETO;
        }
    }

    pub fn curar(&mut self) {
        if !self.esta_derribada() {
            self.casco = (self.casco + 1).min(CASCO_COMPLETO);
        }
    }

    pub fn asegurar_casco(&mut self, minimo: u32) {
        if !self.esta_derribada() {
            self.casco = self.casco.max(minimo.min(CASCO_COMPLETO));
        }
    }

    pub fn empuje(&self) -> f32 {
        (self.velocidad.length() / VELOCIDAD_MAXIMA).min(1.0)
    }

    pub fn posicion(&self) -> Vec2 {
        self.posicion
    }

    pub fn velocidad(&self) -> Vec2 {
        self.velocidad
    }

    pub fn morro(&self) -> Morro {
        self.morro
    }

    pub fn casco_restante(&self) -> f32 {
        self.casco as f32 / CASCO_COMPLETO as f32
    }

    pub fn esta_derribada(&self) -> bool {
        self.casco == 0
    }

    pub fn termino_de_caer(&self) -> bool {
        self.tiempo_de_caida >= DURACION_DE_CAIDA
    }

    pub fn marca_del_golpe(&self) -> f32 {
        if self.esta_derribada() || self.tiempo_invulnerable <= 0.0 {
            return 0.0;
        }
        let restante = self.tiempo_invulnerable / TIEMPO_INVULNERABLE;
        let transcurrido = TIEMPO_INVULNERABLE - self.tiempo_invulnerable;
        let pulso = 0.5 + 0.5 * (transcurrido * RITMO_DE_PULSO).cos();
        restante * (PULSO_MINIMO + (1.0 - PULSO_MINIMO) * pulso)
    }

    pub fn avisos_de_borde(&self) -> [f32; 4] {
        [
            aviso_de_borde(-self.posicion.x, self.limite.x),
            aviso_de_borde(self.posicion.x, self.limite.x),
            aviso_de_borde(self.posicion.y, self.limite.y),
            aviso_de_borde(-self.posicion.y, self.limite.y),
        ]
    }

    pub fn transformacion(&self) -> Mat4 {
        let empuje = (self.velocidad / VELOCIDAD_MAXIMA).clamp_length_max(1.5);
        let flotacion = (self.tiempo_de_vuelo * RITMO_DE_FLOTACION).sin() * ALTURA_DE_FLOTACION;
        let figura = self.maniobra.map_or((0.0, 0.0, 0.0), |ejecucion| {
            (
                ejecucion.cabeceo(),
                ejecucion.alabeo(),
                ejecucion.adelanto(),
            )
        });
        let lugar = Vec3::new(self.posicion.x, self.posicion.y + flotacion, figura.2);
        let fuerza_del_derrape = self.tiempo_de_derrape / DURACION_DEL_DERRAPE;
        let inclinacion_extra = self.sentido_del_derrape * ALABEO_DEL_DERRAPE * fuerza_del_derrape;
        let giro = self.morro.angulos();
        let actitud = Mat4::from_euler(
            EulerRot::YXZ,
            -giro.x,
            giro.y + figura.0,
            -empuje.x * ALABEO_MAXIMO + self.tiempo_de_caida * GIRO_DE_CAIDA - inclinacion_extra
                + figura.1
                + self.inclinacion,
        );
        Mat4::from_translation(lugar)
            * actitud
            * Mat4::from_rotation_y(GIRO_DEL_MODELO)
            * Mat4::from_scale(Vec3::splat(TAMANIO))
    }

    fn exceso(&self) -> Vec2 {
        self.posicion - self.posicion.clamp(-self.limite, self.limite)
    }

    fn seguir_la_maniobra(&mut self, delta: f32) {
        let Some(ejecucion) = self.maniobra.as_mut() else {
            return;
        };
        if let Some(subida) = ejecucion.velocidad_vertical() {
            self.velocidad.y = subida;
        }
        if let Some(velocidad) = ejecucion.velocidad_en_helice() {
            self.velocidad = velocidad;
        }
        if !ejecucion.avanzar(delta) {
            self.maniobra = None;
        }
    }

    fn caer(&mut self, delta: f32) {
        self.tiempo_de_caida += delta;
        self.velocidad.y -= GRAVEDAD_DE_CAIDA * delta;
        self.posicion += self.velocidad * delta;
    }
}

fn aviso_de_borde(coordenada: f32, limite: f32) -> f32 {
    ((coordenada - (limite - MARGEN_DE_AVISO)) / (MARGEN_DE_AVISO * 2.0)).clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "pruebas_de_la_nave.rs"]
mod pruebas;
