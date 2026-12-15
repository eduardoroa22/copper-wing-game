use glam::{Mat4, Vec2};

use super::punteria_de_ensayo::{Objetivo, Punteria, elegir_blanco, esta_casi_recto, lugar};
use super::simulacion::Simulacion;
use crate::motor::{Entrada, Interfaz, Tecla};
use crate::utilidades::Azar;

const UMBRAL_DE_TECLA: f32 = 0.25;
const CALOR_PARA_SOLTAR: f32 = 0.82;
const CALOR_PARA_VOLVER: f32 = 0.4;
const DESCANSO_DE_LA_BOMBA: f32 = 6.0;
const DESCANSO_DEL_DERRAPE: f32 = 0.6;
const AVANCE_SUPUESTO: f32 = 70.0;
const BOMBA_AL_ENGRANAJE: (f32, f32) = (-122.0, -100.0);
const VUELO_DE_LA_BOMBA: f32 = 64.0;
const MORRO_RECTO_PARA_LA_BOMBA: f32 = 0.35;
const EMPUJE_PARA_ESQUIVAR: f32 = 0.2;
const VISTA_DE_TIROS: f32 = -60.0;
const AVISO_DE_EMBESTIDA: f32 = 2.0;
const ACECHO_DEL_JEFE: (f32, f32) = (-86.0, -74.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Destreza {
    Quieto,
    Novato,
    Habil,
}

pub struct Piloto {
    destreza: Destreza,
    azar: Azar,
    rumbo: Vec2,
    punteria: Punteria,
    acecho_del_jefe: f32,
    espera_de_reaccion: f32,
    espera_de_bomba: f32,
    espera_de_derrape: f32,
    deja_enfriar: bool,
}

fn tamanio(transformacion: Mat4) -> f32 {
    transformacion.x_axis.truncate().length()
}

fn huida(yo: Vec2, peligro: Vec2, margen: f32) -> Vec2 {
    let separacion = yo - peligro;
    let distancia = separacion.length();
    if distancia >= margen {
        return Vec2::ZERO;
    }
    separacion.normalize_or(Vec2::X) * (1.0 - distancia / margen)
}

impl Piloto {
    pub fn nuevo(destreza: Destreza, semilla: u32) -> Self {
        Self {
            destreza,
            azar: Azar::nuevo(semilla),
            rumbo: Vec2::ZERO,
            punteria: Punteria::default(),
            acecho_del_jefe: 0.0,
            espera_de_reaccion: 0.0,
            espera_de_bomba: 0.0,
            espera_de_derrape: 0.0,
            deja_enfriar: false,
        }
    }

    pub fn pilotar(&mut self, simulacion: &Simulacion, delta: f32) -> Entrada {
        let mut entrada = Entrada::default();
        if self.destreza == Destreza::Quieto {
            return entrada;
        }
        self.espera_de_reaccion -= delta;
        self.espera_de_bomba -= delta;
        self.espera_de_derrape -= delta;
        self.vigilar_al_jefe(simulacion, delta);
        if self.espera_de_reaccion <= 0.0 {
            self.espera_de_reaccion = self.tiempo_de_reaccion();
            self.rumbo = self.elegir_rumbo(simulacion);
        }
        if let Some(mando) = self.punteria.mando(simulacion, AVANCE_SUPUESTO) {
            self.rumbo = mando;
        }
        self.pulsar_rumbo(&mut entrada);
        self.disparar(simulacion, &mut entrada);
        if self.destreza == Destreza::Habil {
            self.usar_derrape(simulacion, &mut entrada);
            self.usar_bomba(simulacion, &mut entrada);
        }
        entrada
    }

    fn tiempo_de_reaccion(&mut self) -> f32 {
        match self.destreza {
            Destreza::Novato => self.azar.entre(0.25, 0.45),
            _ => self.azar.entre(0.03, 0.08),
        }
    }

    fn vigilar_al_jefe(&mut self, simulacion: &Simulacion, delta: f32) {
        let (desde, hasta) = ACECHO_DEL_JEFE;
        let acecha = simulacion
            .amenazas
            .jefes()
            .map(lugar)
            .any(|jefe| jefe.z > desde && jefe.z < hasta);
        self.acecho_del_jefe = if acecha {
            self.acecho_del_jefe + delta
        } else {
            0.0
        };
    }

    fn alcance_de_vista(&self) -> f32 {
        match self.destreza {
            Destreza::Novato => -32.0,
            _ => -60.0,
        }
    }

    fn vista_del_interior(&self) -> f32 {
        match self.destreza {
            Destreza::Novato => -120.0,
            _ => -200.0,
        }
    }

    fn elegir_rumbo(&mut self, simulacion: &Simulacion) -> Vec2 {
        let yo = simulacion.nave.posicion();
        let vista = self.alcance_de_vista();
        let mut empuje = Vec2::ZERO;
        for silo in simulacion.silos.transformaciones() {
            let centro = lugar(silo);
            if centro.z > vista && centro.z < 6.0 {
                empuje += huida(yo, centro.truncate(), tamanio(silo) * 0.5 + 2.5) * 3.0;
            }
        }
        for tiro in simulacion.tiros_enemigos.transformaciones().map(lugar) {
            if tiro.z > VISTA_DE_TIROS && tiro.z < 2.0 {
                empuje += huida(yo, tiro.truncate(), 4.5) * 3.0;
            }
        }
        for jefe in simulacion.amenazas.jefes().map(lugar) {
            let va_a_embestir = self.acecho_del_jefe > AVISO_DE_EMBESTIDA;
            if jefe.z > ACECHO_DEL_JEFE.1 || (jefe.z > -100.0 && va_a_embestir) {
                empuje += huida(yo, jefe.truncate(), 13.0) * 4.0;
            }
        }
        for fumigador in simulacion.amenazas.fumigadores() {
            if fumigador.z > -40.0 {
                empuje += huida(yo, fumigador.truncate(), 7.0) * 3.0;
            }
        }
        for vigia in simulacion.amenazas.espantapajaros() {
            if vigia.z > -30.0 {
                empuje += huida(yo, vigia.truncate(), 4.0) * 3.0;
            }
        }
        for segador in simulacion.amenazas.segadores().map(lugar) {
            if segador.z > -25.0 {
                empuje += huida(yo, segador.truncate(), 4.5) * 3.0;
            }
        }
        for (centro, radio) in simulacion.amenazas.peligros() {
            if centro.z > vista && centro.z < 4.0 {
                empuje += huida(yo, centro.truncate(), radio + 3.5) * 3.0;
            }
        }
        let desvio = Vec2::new(self.azar.entre(-1.5, 1.5), self.azar.entre(-1.5, 1.5));
        let vista_interior = self.vista_del_interior();
        let seguro = simulacion
            .incursion
            .punto_seguro(yo, vista_interior, AVANCE_SUPUESTO);
        let esquiva = empuje.length() > EMPUJE_PARA_ESQUIVAR;
        let objetivo = elegir_blanco(simulacion);
        let apunta = seguro.is_none() && !esquiva && matches!(objetivo, Objetivo::Enemigo(_));
        self.punteria.fijar(apunta, desvio);
        if let Some(seguro) = seguro {
            let hacia_lo_seguro = (seguro + desvio - yo) * 0.35;
            return (empuje + hacia_lo_seguro).clamp_length_max(1.0);
        }
        let destino = match objetivo {
            Objetivo::Enemigo(punto) | Objetivo::Premio(punto) => punto.truncate(),
            Objetivo::Ninguno => Vec2::ZERO,
        };
        let hacia_el_destino = ((destino + desvio - yo) * 0.25).clamp_length_max(0.9);
        (empuje + hacia_el_destino).clamp_length_max(1.0)
    }

    fn pulsar_rumbo(&self, entrada: &mut Entrada) {
        if self.punteria.esta_activa() {
            entrada.fijar_palanca(self.rumbo);
            return;
        }
        let teclas = [
            (self.rumbo.x > UMBRAL_DE_TECLA, Tecla::KeyD),
            (self.rumbo.x < -UMBRAL_DE_TECLA, Tecla::KeyA),
            (self.rumbo.y > UMBRAL_DE_TECLA, Tecla::KeyW),
            (self.rumbo.y < -UMBRAL_DE_TECLA, Tecla::KeyS),
        ];
        for (_, tecla) in teclas.iter().filter(|(hace_falta, _)| *hace_falta) {
            entrada.pulsar(*tecla);
        }
    }

    fn disparar(&mut self, simulacion: &Simulacion, entrada: &mut Entrada) {
        let mut interfaz = Interfaz::default();
        simulacion.arsenal.anotar_en(&mut interfaz);
        let calor = interfaz.barra_secundaria;
        if calor >= CALOR_PARA_SOLTAR {
            self.deja_enfriar = true;
        } else if calor <= CALOR_PARA_VOLVER {
            self.deja_enfriar = false;
        }
        if !self.deja_enfriar {
            entrada.pulsar(Tecla::Space);
        }
    }

    fn usar_derrape(&mut self, simulacion: &Simulacion, entrada: &mut Entrada) {
        if self.espera_de_derrape > 0.0 {
            return;
        }
        let yo = simulacion.nave.posicion();
        let tiro_encima = simulacion
            .tiros_enemigos
            .transformaciones()
            .map(lugar)
            .find(|tiro| tiro.z > -16.0 && tiro.z < 0.0 && tiro.truncate().distance(yo) < 2.4);
        let embestida = simulacion
            .amenazas
            .jefes()
            .map(lugar)
            .find(|jefe| jefe.z > -45.0 && jefe.z < 0.0 && jefe.truncate().distance(yo) < 10.0);
        if let Some(peligro) = tiro_encima.or(embestida) {
            let hacia_la_derecha = yo.x >= peligro.x;
            entrada.pulsar(if hacia_la_derecha {
                Tecla::KeyE
            } else {
                Tecla::KeyQ
            });
            self.espera_de_derrape = DESCANSO_DEL_DERRAPE;
        }
    }

    fn usar_bomba(&mut self, simulacion: &Simulacion, entrada: &mut Entrada) {
        if self.espera_de_bomba > 0.0 {
            return;
        }
        if !esta_casi_recto(&simulacion.nave, MORRO_RECTO_PARA_LA_BOMBA) {
            return;
        }
        let nave = &simulacion.nave;
        let centro = nave.posicion().extend(0.0) + nave.morro().rumbo() * VUELO_DE_LA_BOMBA;
        let amenazas = &simulacion.amenazas;
        let segadores_a_tiro = amenazas
            .segadores()
            .map(lugar)
            .filter(|segador| segador.distance(centro) < 22.0)
            .count();
        let jefe_a_tiro = amenazas
            .jefes()
            .map(lugar)
            .any(|jefe| jefe.distance(centro) < 22.0);
        let (desde, hasta) = BOMBA_AL_ENGRANAJE;
        let engranaje_a_tiro = simulacion.incursion.engranaje_a_tiro_de_bomba(desde, hasta);
        if segadores_a_tiro >= 3 || jefe_a_tiro || engranaje_a_tiro {
            entrada.pulsar(Tecla::KeyF);
            self.espera_de_bomba = DESCANSO_DE_LA_BOMBA;
        }
    }
}
