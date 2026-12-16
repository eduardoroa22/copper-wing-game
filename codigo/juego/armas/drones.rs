use std::f32::consts::TAU;

use glam::{Mat4, Quat, Vec3};

use super::misiles::mas_calientes;
use crate::juego::amenazas::Blanco;
use crate::juego::arena::Traslado;
use crate::juego::carga::seguir;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use crate::utilidades::factor_de_suavizado;

pub const RADIO_DEL_TIRO_DE_DRON: f32 = 0.8;
const DURACION_DE_LA_SALIDA: f32 = 14.0;
const RECARGA: f32 = 16.0;
const RAPIDEZ_MAXIMA: f32 = 95.0;
const AGILIDAD: f32 = 3.4;
const DISTANCIA_DE_ATAQUE: f32 = 20.0;
const ALCANCE_DE_TIRO: f32 = 60.0;
const TIROS_POR_SEGUNDO: f32 = 2.6;
const RAPIDEZ_DEL_TIRO: f32 = 190.0;
const SEMIANGULO_DE_BUSQUEDA: f32 = 1.1;
const RADIO_DE_LA_ESCOLTA: f32 = 5.2;
const CERCANIA_PARA_VOLVER: f32 = 2.4;
const TAMANIO: f32 = 1.5;

pub struct Dron {
    pub lugar: Vec3,
    velocidad: Vec3,
    blanco: Option<Vec3>,
    espera: f32,
    fase: f32,
}

impl Dron {
    pub fn forma(&self) -> Mat4 {
        let frente = self
            .blanco
            .map_or(Vec3::NEG_Z, |blanco| blanco - self.lugar)
            .normalize_or(Vec3::NEG_Z);
        let giro = Quat::from_rotation_arc(Vec3::Z, frente);
        let alabeo = Quat::from_rotation_z((-self.velocidad.x * 0.012).clamp(-0.5, 0.5));
        Mat4::from_scale_rotation_translation(Vec3::splat(TAMANIO), giro * alabeo, self.lugar)
    }
}

pub struct Drones {
    cuantos: u32,
    fuera: Vec<Dron>,
    tiempo: f32,
    recarga: f32,
    reloj: f32,
    tiros: Proyectiles,
}

impl Drones {
    pub fn con(cuantos: u32) -> Self {
        Self {
            cuantos,
            fuera: Vec::new(),
            tiempo: 0.0,
            recarga: 0.0,
            reloj: 0.0,
            tiros: Proyectiles::nuevos(0.3, 3.0, 0.6),
        }
    }

    pub fn actualizar(
        &mut self,
        pide: bool,
        nave: Mat4,
        blancos: &[Blanco],
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        self.reloj += delta;
        self.tiros.actualizar(delta);
        let base = nave.w_axis.truncate();
        if self.fuera.is_empty() {
            self.recarga = (self.recarga - delta).max(0.0);
            if pide && self.cuantos > 0 && self.recarga <= 0.0 {
                self.salir(base);
                sucesos.push(Suceso::DronesFuera);
            }
            return;
        }
        self.tiempo += delta;
        let vuelven = self.tiempo >= DURACION_DE_LA_SALIDA;
        let presas = mas_calientes(
            base,
            Vec3::NEG_Z,
            blancos,
            SEMIANGULO_DE_BUSQUEDA,
            self.cuantos as usize,
        );
        let (reloj, tiros) = (self.reloj, &mut self.tiros);
        for (numero, dron) in self.fuera.iter_mut().enumerate() {
            let previo = dron
                .blanco
                .and_then(|previo| seguir(previo, blancos, delta))
                .filter(|presa| presa.centro.z < base.z - 4.0);
            let presa =
                previo.or_else(|| (!presas.is_empty()).then(|| presas[numero % presas.len()]));
            dron.blanco = presa.filter(|_| !vuelven).map(|presa| presa.centro);
            let destino = match dron.blanco {
                Some(presa) => puesto_de_ataque(base, presa, dron.fase + reloj),
                None if vuelven => base,
                None => base + escolta(dron.fase + reloj * 0.8),
            };
            let deseada = ((destino - dron.lugar) * AGILIDAD).clamp_length_max(RAPIDEZ_MAXIMA);
            dron.velocidad = dron
                .velocidad
                .lerp(deseada, factor_de_suavizado(AGILIDAD * 2.0, delta));
            dron.lugar += dron.velocidad * delta;
            dron.espera -= delta;
            if let Some(presa) = dron.blanco
                && dron.espera <= 0.0
                && presa.distance(dron.lugar) <= ALCANCE_DE_TIRO
            {
                dron.espera = 1.0 / TIROS_POR_SEGUNDO;
                let rumbo = (presa - dron.lugar).normalize_or(Vec3::NEG_Z);
                tiros.lanzar(dron.lugar + rumbo, rumbo * RAPIDEZ_DEL_TIRO);
                sucesos.push(Suceso::DisparoDeDron);
            }
        }
        if vuelven {
            self.fuera
                .retain(|dron| dron.lugar.distance(base) > CERCANIA_PARA_VOLVER);
            if self.fuera.is_empty() {
                self.recarga = RECARGA;
                sucesos.push(Suceso::DronesVuelven);
            }
        }
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for dron in &mut self.fuera {
            dron.lugar = traslado.solidario(dron.lugar);
            dron.velocidad = traslado.girar(dron.velocidad);
            dron.blanco = dron.blanco.map(|blanco| traslado.solidario(blanco));
        }
        self.tiros.girar_con_la_nave(traslado);
    }

    pub fn tiros(&self) -> &Proyectiles {
        &self.tiros
    }

    pub fn tiros_mut(&mut self) -> &mut Proyectiles {
        &mut self.tiros
    }

    pub fn fuera(&self) -> &[Dron] {
        &self.fuera
    }

    pub fn cuantos(&self) -> u32 {
        self.cuantos
    }

    pub fn recarga(&self) -> f32 {
        self.recarga
    }

    pub fn tiempo_restante(&self) -> f32 {
        (DURACION_DE_LA_SALIDA - self.tiempo).max(0.0)
    }

    fn salir(&mut self, base: Vec3) {
        self.tiempo = 0.0;
        self.fuera = (0..self.cuantos)
            .map(|numero| {
                let fase = numero as f32 / self.cuantos as f32 * TAU;
                Dron {
                    lugar: base,
                    velocidad: Vec3::new(fase.cos() * 30.0, 18.0, -20.0),
                    blanco: None,
                    espera: 0.5 + 0.12 * numero as f32,
                    fase,
                }
            })
            .collect();
    }
}

fn escolta(angulo: f32) -> Vec3 {
    Vec3::new(
        angulo.cos() * RADIO_DE_LA_ESCOLTA,
        1.8 + angulo.sin() * 1.6,
        -3.0 + angulo.sin() * 2.0,
    )
}

fn puesto_de_ataque(base: Vec3, presa: Vec3, angulo: f32) -> Vec3 {
    let hacia_casa = (base - presa).normalize_or(Vec3::Z);
    let giro = Vec3::new((angulo * 1.7).cos() * 7.0, (angulo * 1.7).sin() * 5.0, 0.0);
    presa + hacia_casa * DISTANCIA_DE_ATAQUE + giro
}
