use std::collections::HashSet;

use glam::Vec2;
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::PhysicalKey;

pub use winit::keyboard::KeyCode as Tecla;

const ZONA_MUERTA: f32 = 0.2;
const TECLAS_IZQUIERDA: [Tecla; 2] = [Tecla::KeyA, Tecla::ArrowLeft];
const TECLAS_DERECHA: [Tecla; 2] = [Tecla::KeyD, Tecla::ArrowRight];
const TECLAS_ARRIBA: [Tecla; 2] = [Tecla::KeyW, Tecla::ArrowUp];
const TECLAS_ABAJO: [Tecla; 2] = [Tecla::KeyS, Tecla::ArrowDown];

#[derive(Default)]
pub struct Entrada {
    pulsadas: HashSet<Tecla>,
    recien_pulsadas: HashSet<Tecla>,
    palanca: Vec2,
    palanca_de_la_mira: Vec2,
}

impl Entrada {
    pub fn registrar(&mut self, evento: &KeyEvent) {
        let PhysicalKey::Code(tecla) = evento.physical_key else {
            return;
        };
        match evento.state {
            ElementState::Pressed => self.pulsar(tecla),
            ElementState::Released => self.soltar(tecla),
        }
    }

    pub fn pulsar(&mut self, tecla: Tecla) {
        if self.pulsadas.insert(tecla) {
            self.recien_pulsadas.insert(tecla);
        }
    }

    pub fn soltar(&mut self, tecla: Tecla) {
        self.pulsadas.remove(&tecla);
    }

    pub fn mover_palanca(&mut self, horizontal: Option<f32>, vertical: Option<f32>) {
        mover_ejes(&mut self.palanca, horizontal, vertical);
    }

    #[cfg(test)]
    pub fn fijar_palanca(&mut self, palanca: Vec2) {
        self.palanca = palanca.clamp(-Vec2::ONE, Vec2::ONE);
    }

    pub fn mover_palanca_de_la_mira(&mut self, horizontal: Option<f32>, vertical: Option<f32>) {
        mover_ejes(&mut self.palanca_de_la_mira, horizontal, vertical);
    }

    pub fn soltar_todo(&mut self) {
        self.palanca = Vec2::ZERO;
        self.palanca_de_la_mira = Vec2::ZERO;
        self.pulsadas.clear();
        self.recien_pulsadas.clear();
    }

    pub fn cerrar_cuadro(&mut self) {
        self.recien_pulsadas.clear();
    }

    pub fn esta_pulsada(&self, tecla: Tecla) -> bool {
        self.pulsadas.contains(&tecla)
    }

    pub fn fue_pulsada(&self, tecla: Tecla) -> bool {
        self.recien_pulsadas.contains(&tecla)
    }

    pub fn direccion(&self) -> Vec2 {
        let horizontal = self.eje(&TECLAS_DERECHA) - self.eje(&TECLAS_IZQUIERDA);
        let vertical = self.eje(&TECLAS_ARRIBA) - self.eje(&TECLAS_ABAJO);
        (Vec2::new(horizontal, vertical) + self.palanca).clamp_length_max(1.0)
    }

    pub fn desvio_de_la_mira(&self) -> Vec2 {
        self.palanca_de_la_mira.clamp_length_max(1.0)
    }

    fn eje(&self, teclas: &[Tecla]) -> f32 {
        let alguna_pulsada = teclas.iter().any(|tecla| self.pulsadas.contains(tecla));
        if alguna_pulsada { 1.0 } else { 0.0 }
    }
}

fn mover_ejes(ejes: &mut Vec2, horizontal: Option<f32>, vertical: Option<f32>) {
    let filtrar = |valor: f32| {
        if valor.abs() < ZONA_MUERTA {
            0.0
        } else {
            valor
        }
    };
    if let Some(valor) = horizontal {
        ejes.x = filtrar(valor);
    }
    if let Some(valor) = vertical {
        ejes.y = filtrar(valor);
    }
}
