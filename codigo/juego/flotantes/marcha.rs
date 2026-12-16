use glam::{Mat4, Quat, Vec3};

use crate::utilidades::factor_de_suavizado;

const RAPIDEZ_DE_LLEGADA: f32 = 2.0;
const EMPUJE_DE_LA_SALIDA: f32 = 150.0;
const ENTRADA: f32 = -620.0;
const LEJANIA_DE_LA_SALIDA: f32 = -640.0;
const MARGEN_DE_LLEGADA: f32 = 12.0;

#[derive(Clone, Copy)]
pub struct Plan {
    pub puesto: f32,
    pub permanencia: f32,
    pub amplitud: f32,
    pub ritmo: f32,
    pub calado: f32,
    pub base: f32,
}

pub struct Marcha {
    lugar: Vec3,
    centro: f32,
    reloj: f32,
    en_faena: f32,
    plan: Plan,
}

impl Marcha {
    pub fn nueva(plan: Plan, centro: f32, nivel: f32) -> Self {
        Self {
            lugar: Vec3::new(centro, nivel + plan.calado, ENTRADA),
            centro,
            reloj: 0.0,
            en_faena: 0.0,
            plan,
        }
    }

    pub fn actualizar(&mut self, nivel: f32, delta: f32) {
        self.reloj += delta;
        if self.se_va() {
            self.lugar.z -= EMPUJE_DE_LA_SALIDA * delta;
        } else {
            let falta = self.plan.puesto - self.lugar.z;
            self.lugar.z += falta * factor_de_suavizado(RAPIDEZ_DE_LLEGADA, delta);
            if self.trabaja() {
                self.en_faena += delta;
            }
        }
        let vaiven = (self.en_faena * self.plan.ritmo).sin() * self.plan.amplitud;
        self.lugar.x = self.centro + vaiven;
        self.lugar.y = nivel + self.plan.calado + (self.reloj * 1.7).sin() * 0.35;
    }

    pub fn trabaja(&self) -> bool {
        !self.se_va() && (self.lugar.z - self.plan.puesto).abs() <= MARGEN_DE_LLEGADA
    }

    pub fn se_va(&self) -> bool {
        self.en_faena >= self.plan.permanencia
    }

    pub fn ya_no_esta(&self) -> bool {
        self.se_va() && self.lugar.z < LEJANIA_DE_LA_SALIDA
    }

    pub fn lugar(&self) -> Vec3 {
        self.lugar
    }

    pub fn velocidad(&self) -> Vec3 {
        let lateral = if self.trabaja() {
            (self.en_faena * self.plan.ritmo).cos() * self.plan.amplitud * self.plan.ritmo
        } else {
            0.0
        };
        Vec3::X * lateral
    }

    pub fn forma(&self, tamanio: f32, giro: f32) -> Mat4 {
        let balanceo = (self.reloj * 1.3).sin() * 0.04;
        Mat4::from_scale_rotation_translation(
            Vec3::splat(tamanio),
            Quat::from_rotation_y(giro) * Quat::from_rotation_z(balanceo),
            self.lugar + Vec3::Y * (self.plan.base - self.plan.calado),
        )
    }
}
