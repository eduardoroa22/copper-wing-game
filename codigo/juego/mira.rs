use glam::Vec2;

use super::amenazas::Blanco;
use super::arsenal::{RADIO_DEL_LASER, SALIDA_DEL_LASER, VELOCIDAD_DEL_LASER, VIDA_DEL_LASER};
use super::simulacion::Simulacion;
use super::sucesos::Suceso;
use crate::motor::{Interfaz, Mira};

const DISTANCIA_DEL_MARCO: f32 = 30.0;
const DISTANCIA_DEL_ROMBO: f32 = 80.0;
const CERCANIA_MINIMA: f32 = 3.0;
const HOLGURA_DE_ENTRADA: f32 = 0.3;
const HOLGURA_DE_SALIDA: f32 = 1.2;
const TIEMPO_DE_ENTRADA: f32 = 0.07;
const TIEMPO_DE_SALIDA: f32 = 0.15;
const DURACION_DEL_IMPACTO: f32 = 0.08;
const DURACION_DEL_DERRIBO: f32 = 0.14;
const PULSACION_DEL_RETROCESO: f32 = 50.0;
const AMORTIGUAMIENTO_DEL_RETROCESO: f32 = 0.55;
const FIN_DEL_RETROCESO: f32 = 0.3;
const PULSOS_POR_SEGUNDO: f32 = 4.0;
const BRILLO_MINIMO_DEL_PULSO: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Acierto {
    Impacto,
    Derribo,
}

#[derive(Default)]
pub struct EstadoDeLaMira {
    alerta: f32,
    acierto: f32,
    duracion_del_acierto: f32,
    hay_derribo: bool,
    desde_el_disparo: Option<f32>,
    desde_el_sobrecalentamiento: Option<f32>,
}

impl EstadoDeLaMira {
    pub fn actualizar(&mut self, sucesos: &[Suceso], simulacion: &Simulacion, delta: f32) {
        let blancos = if puede_apuntar(simulacion) {
            let mut blancos = simulacion.amenazas.blancos();
            blancos.extend(simulacion.incursion.blancos());
            blancos
        } else {
            Vec::new()
        };
        self.apuntar(origen_de_la_linea(simulacion), &blancos, delta);
        self.apagar_el_acierto(delta);
        if let Some(acierto) = sucesos.iter().filter_map(acierto_de).max() {
            self.marcar(acierto);
        }
        self.retroceder(sucesos.contains(&Suceso::Disparo), delta);
        self.contar_el_sobrecalentamiento(simulacion.arsenal.esta_sobrecalentado(), delta);
    }

    pub fn anotar_en(&self, interfaz: &mut Interfaz, simulacion: &Simulacion) {
        if !puede_apuntar(simulacion) {
            return;
        }
        let origen = origen_de_la_linea(simulacion);
        interfaz.mira = Some(Mira {
            cercana: origen.extend(-DISTANCIA_DEL_MARCO),
            lejana: origen.extend(-DISTANCIA_DEL_ROMBO),
            alerta: self
                .desde_el_sobrecalentamiento
                .map_or(self.alerta, pulso_del_sobrecalentamiento),
            acierto: self.acierto,
            retroceso: self.desde_el_disparo.map_or(0.0, retroceso_amortiguado),
            derribo: f32::from(self.hay_derribo),
        });
    }

    fn apuntar(&mut self, origen: Vec2, blancos: &[Blanco], delta: f32) {
        let holgura = if self.alerta > 0.0 {
            HOLGURA_DE_SALIDA
        } else {
            HOLGURA_DE_ENTRADA
        };
        self.alerta = if hay_blanco_en_la_linea(origen, blancos, holgura) {
            (self.alerta + delta / TIEMPO_DE_ENTRADA).min(1.0)
        } else {
            (self.alerta - delta / TIEMPO_DE_SALIDA).max(0.0)
        };
    }

    fn apagar_el_acierto(&mut self, delta: f32) {
        if self.acierto <= 0.0 {
            return;
        }
        self.acierto = (self.acierto - delta / self.duracion_del_acierto).max(0.0);
        if self.acierto <= 0.0 {
            self.hay_derribo = false;
        }
    }

    fn marcar(&mut self, acierto: Acierto) {
        self.acierto = 1.0;
        self.hay_derribo = acierto == Acierto::Derribo;
        self.duracion_del_acierto = if self.hay_derribo {
            DURACION_DEL_DERRIBO
        } else {
            DURACION_DEL_IMPACTO
        };
    }

    fn retroceder(&mut self, hubo_disparo: bool, delta: f32) {
        self.desde_el_disparo = if hubo_disparo {
            Some(0.0)
        } else {
            self.desde_el_disparo
                .map(|tiempo| tiempo + delta)
                .filter(|tiempo| *tiempo <= FIN_DEL_RETROCESO)
        };
    }

    fn contar_el_sobrecalentamiento(&mut self, esta_sobrecalentado: bool, delta: f32) {
        self.desde_el_sobrecalentamiento = esta_sobrecalentado.then(|| {
            self.desde_el_sobrecalentamiento
                .map_or(0.0, |tiempo| tiempo + delta)
        });
    }
}

fn pulso_del_sobrecalentamiento(tiempo: f32) -> f32 {
    let onda = 0.5 + 0.5 * (std::f32::consts::TAU * PULSOS_POR_SEGUNDO * tiempo).cos();
    BRILLO_MINIMO_DEL_PULSO + (1.0 - BRILLO_MINIMO_DEL_PULSO) * onda
}

fn puede_apuntar(simulacion: &Simulacion) -> bool {
    !simulacion.nave.esta_derribada() && !simulacion.nivel.esta_terminado()
}

fn origen_de_la_linea(simulacion: &Simulacion) -> Vec2 {
    simulacion.nave.posicion() + Vec2::new(0.0, SALIDA_DEL_LASER.y)
}

fn acierto_de(suceso: &Suceso) -> Option<Acierto> {
    match suceso {
        Suceso::ImpactoEnSilo | Suceso::ImpactoEnJefe | Suceso::ImpactoEnEnemigo => {
            Some(Acierto::Impacto)
        }
        Suceso::SegadorDerribado
        | Suceso::EspantapajarosDerribado
        | Suceso::FumigadorDerribado
        | Suceso::FumigadorDerribadoATiempo
        | Suceso::SiloRoto
        | Suceso::PuntoDebilRoto
        | Suceso::BocaAbierta
        | Suceso::JefeDerribado
        | Suceso::ReguladorRoto
        | Suceso::CosechadoraVencida => Some(Acierto::Derribo),
        _ => None,
    }
}

fn retroceso_amortiguado(tiempo: f32) -> f32 {
    if tiempo > FIN_DEL_RETROCESO {
        return 0.0;
    }
    let amortiguado = PULSACION_DEL_RETROCESO
        * (1.0 - AMORTIGUAMIENTO_DEL_RETROCESO * AMORTIGUAMIENTO_DEL_RETROCESO).sqrt();
    let caida = AMORTIGUAMIENTO_DEL_RETROCESO * PULSACION_DEL_RETROCESO;
    (-caida * tiempo).exp() * (amortiguado * tiempo).cos()
}

pub fn hay_blanco_en_la_linea(origen: Vec2, blancos: &[Blanco], holgura: f32) -> bool {
    blancos
        .iter()
        .any(|blanco| esta_en_la_linea(origen, blanco, holgura))
}

fn esta_en_la_linea(origen: Vec2, blanco: &Blanco, holgura: f32) -> bool {
    let centro = blanco.centro;
    let cierre = VELOCIDAD_DEL_LASER + blanco.velocidad.z;
    if centro.z >= -CERCANIA_MINIMA || cierre <= 0.0 {
        return false;
    }
    let vuelo = -centro.z / cierre;
    if vuelo > VIDA_DEL_LASER {
        return false;
    }
    let previsto = centro.truncate() + blanco.velocidad.truncate() * vuelo;
    previsto.distance(origen) <= blanco.radio + RADIO_DEL_LASER + holgura
}

#[cfg(test)]
#[path = "pruebas_de_la_mira.rs"]
mod pruebas;
