use glam::{Vec2, Vec3};

use super::punteria_de_ensayo::lugar;
use super::simulacion::Simulacion;
use crate::motor::{Entrada, Tecla};
use crate::utilidades::Azar;

const CUADRO: f32 = 1.0 / 60.0;
const RAPIDEZ_DEL_LASER: f32 = 240.0;
const GANANCIA: f32 = 2.6;
const ANGULO_DE_MEDIA_VUELTA: f32 = 2.4;
const ANGULO_DE_TIRO: f32 = 0.16;
const ALCANCE: f32 = 260.0;
const CADENCIA: f32 = 0.32;
const DESCANSO_DE_LA_ESQUIVA: f32 = 1.1;
const SEGUNDO_TOQUE: f32 = 0.12;
const EMBESTIDA_ENCIMA: f32 = 60.0;
const ANCHO_DE_LA_EMBESTIDA: f32 = 26.0;
const VISTA_DE_LA_EMBESTIDA: f32 = 190.0;
const JEFE_ENCIMA: f32 = 65.0;
const TIRO_ENCIMA: f32 = 18.0;

pub struct PilotoDeLaArena {
    azar: Azar,
    reaccion: f32,
    punteria: f32,
    sabe_esquivar: bool,
    espera: f32,
    palanca: Vec2,
    espera_de_tiro: f32,
    espera_de_esquiva: f32,
    segundo_toque: Option<(f32, Tecla)>,
}

impl PilotoDeLaArena {
    pub fn novato(semilla: u32) -> Self {
        Self::con_pulso(semilla, 0.35, 0.14, false)
    }

    pub fn habil(semilla: u32) -> Self {
        Self::con_pulso(semilla, 0.06, 0.02, true)
    }

    fn con_pulso(semilla: u32, reaccion: f32, punteria: f32, sabe_esquivar: bool) -> Self {
        Self {
            azar: Azar::nuevo(semilla),
            reaccion,
            punteria,
            sabe_esquivar,
            espera: 0.0,
            palanca: Vec2::ZERO,
            espera_de_tiro: 0.0,
            espera_de_esquiva: 0.0,
            segundo_toque: None,
        }
    }

    pub fn pilotar(&mut self, simulacion: &Simulacion) -> Entrada {
        let mut entrada = Entrada::default();
        self.espera -= CUADRO;
        self.espera_de_tiro -= CUADRO;
        self.espera_de_esquiva -= CUADRO;
        let nave = simulacion.nave.posicion().extend(0.0);
        if self.sabe_esquivar {
            self.esquivar(simulacion, nave, &mut entrada);
        }
        let blancos = simulacion.blancos_a_tiro();
        let presa = blancos
            .iter()
            .map(|blanco| {
                let vuelo = blanco.centro.length() / RAPIDEZ_DEL_LASER;
                blanco.centro + blanco.velocidad * vuelo
            })
            .min_by(|uno, otro| costo(*uno).total_cmp(&costo(*otro)));
        let Some(presa) = presa else {
            return entrada;
        };
        let hacia = presa - nave;
        let minima = if simulacion.hay_asedio() { 60.0 } else { 35.0 };
        let giro = hacia.x.atan2(-hacia.z);
        let subida = hacia
            .y
            .atan2(hacia.truncate().with_y(0.0).length().max(-hacia.z));
        if self.espera <= 0.0 {
            self.espera = self.reaccion;
            let mut error = || self.azar.entre(-self.punteria, self.punteria);
            let mando = Vec2::new(giro + error(), subida + error()) * GANANCIA;
            self.palanca = mando.clamp(-Vec2::ONE, Vec2::ONE);
            if let Some(peligro) = embestida(simulacion, nave) {
                self.palanca.x = if peligro.x > 0.0 { -1.0 } else { 1.0 };
            } else if let Some(jefe) = jefe_encima(simulacion, nave) {
                self.palanca.x = if jefe.x > 0.0 { -1.0 } else { 1.0 };
                self.palanca.y = 1.0;
            } else if giro.abs() > ANGULO_DE_MEDIA_VUELTA && hacia.length() > minima {
                entrada.pulsar(Tecla::KeyC);
            }
        }
        entrada.fijar_palanca(self.palanca);
        let alineado = simulacion.nave.morro().rumbo().angle_between(hacia) < ANGULO_DE_TIRO;
        if alineado && hacia.length() < ALCANCE && self.espera_de_tiro <= 0.0 {
            self.espera_de_tiro = CADENCIA;
            entrada.pulsar(Tecla::Space);
        }
        entrada
    }

    fn esquivar(&mut self, simulacion: &Simulacion, nave: Vec3, entrada: &mut Entrada) {
        if let Some((espera, tecla)) = self.segundo_toque {
            self.segundo_toque = (espera > 0.0).then_some((espera - CUADRO, tecla));
            if espera <= 0.0 {
                entrada.pulsar(tecla);
            }
            return;
        }
        if self.espera_de_esquiva > 0.0 {
            return;
        }
        let embestida =
            embestida(simulacion, nave).filter(|peligro| peligro.length() < EMBESTIDA_ENCIMA);
        let tiro = simulacion
            .tiros_enemigos
            .trazos()
            .find(|(lugar, velocidad)| {
                let hacia = *lugar - nave;
                let se_acerca = velocidad.dot(hacia) < 0.0;
                se_acerca && hacia.length() < TIRO_ENCIMA && hacia.truncate().length() < 4.0
            })
            .map(|(lugar, _)| lugar - nave);
        if let Some(peligro) = embestida.or(tiro) {
            let tecla = if peligro.x > 0.0 {
                Tecla::KeyQ
            } else {
                Tecla::KeyE
            };
            entrada.pulsar(tecla);
            self.segundo_toque = Some((SEGUNDO_TOQUE, tecla));
            self.espera_de_esquiva = DESCANSO_DE_LA_ESQUIVA;
        }
    }
}

fn embestida(simulacion: &Simulacion, nave: Vec3) -> Option<Vec3> {
    let arena = simulacion.arena.as_ref()?;
    if arena.trillador()?.furia() < 0.5 {
        return None;
    }
    let formas = arena.formas_del_trillador()?;
    let hacia = lugar(formas.cuerpo) - nave;
    let frente = formas.cuerpo.z_axis.truncate().normalize_or(Vec3::Z);
    let paso = hacia + frente * -hacia.dot(frente);
    let viene = frente.dot(hacia) < 0.0 && paso.length() < ANCHO_DE_LA_EMBESTIDA;
    (viene && hacia.length() < VISTA_DE_LA_EMBESTIDA).then_some(hacia)
}

fn jefe_encima(simulacion: &Simulacion, nave: Vec3) -> Option<Vec3> {
    let formas = simulacion.arena.as_ref()?.formas_del_trillador()?;
    let hacia = lugar(formas.cuerpo) - nave;
    (hacia.z < 0.0 && hacia.length() < JEFE_ENCIMA).then_some(hacia)
}

fn costo(lugar: Vec3) -> f32 {
    lugar.length() * (1.0 + lugar.angle_between(Vec3::NEG_Z))
}
