use glam::Vec3;

use super::cuerpo::{COSTADOS, Postura, RADIO_DEL_CASCO, RADIO_DEL_NUCLEO, Zona};
use crate::juego::arena::pilotaje::RADIO_DEL_CERCO;
use crate::juego::arena::presa::Presa;
use crate::juego::sucesos::Suceso;

pub const VIDA: u32 = 340;
const TOPE_POR_APERTURA: u32 = 160;
const DANIO_AL_NUCLEO: u32 = 20;
const DANIO_A_LA_ESPALDA: u32 = 4;
const DANIO_AL_BLINDAJE: u32 = 1;
pub(super) const LLEGADA_A_TIRO: f32 = 170.0;
pub(super) const RAPIDEZ_DE_LLEGADA: f32 = 150.0;
const CARRERILLA: f32 = 85.0;
const RAPIDEZ_DE_LAS_PUAS: f32 = 92.0;
const DURACION_DEL_ACECHO: f32 = 2.0;
const PACIENCIA: f32 = 6.0;
const ANGULO_DE_ATAQUE: f32 = 0.35;
pub(super) const DURACION_DEL_AVISO: f32 = 1.2;
const EMBESTIDA_MAXIMA: f32 = 3.0;
const PASADA_DE_LARGO: f32 = 80.0;
const DURACION_DEL_FRENADO: f32 = 1.1;
const AVISO_DE_LAS_PUAS: f32 = 0.9;
const ENTRE_SALVAS: f32 = 0.75;
const SALVAS: u32 = 3;
const PUAS_POR_SALVA: usize = 7;
const ABERTURA_DEL_ABANICO: f32 = 0.85;
const DURACION_DEL_CALOR: f32 = 8.0;
const TIEMPO_DE_APERTURA: f32 = 0.5;
const NUCLEO_EXPUESTO: f32 = 0.5;
const EMBESTIDAS_ANTES_DEL_CALOR: u32 = 2;
const DURACION_DEL_DESTELLO: f32 = 0.045;
const PAUSA_ENTRE_DESTELLOS: f32 = 0.333;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Llegada,
    Acecho,
    Aviso,
    Embestida,
    Frenado,
    Puas { lanzadas: u32 },
    Sobrecalentado,
}

pub struct Trillador {
    pub(super) postura: Postura,
    pub(super) estado: Estado,
    pub(super) tiempo: f32,
    pub(super) tiempo_total: f32,
    pub(super) giro_del_rodillo: f32,
    pub(super) apertura: f32,
    pub(super) rumbo: Vec3,
    pub(super) velocidad: Vec3,
    pub(super) alabeo: f32,
    destello: f32,
    pausa_del_destello: f32,
    vida: u32,
    embestidas: u32,
    toca_embestir: bool,
    danio_al_nucleo: u32,
    acerto: bool,
}

impl Trillador {
    pub fn llegando_a(lugar: Vec3, presa: Vec3) -> Self {
        let rumbo = (presa - lugar).normalize_or(Vec3::Z);
        Self {
            postura: Postura::mirando_a(lugar, rumbo, 0.0),
            estado: Estado::Llegada,
            tiempo: 0.0,
            tiempo_total: 0.0,
            giro_del_rodillo: 0.0,
            apertura: 0.0,
            rumbo,
            velocidad: rumbo * RAPIDEZ_DE_LLEGADA,
            alabeo: 0.0,
            destello: 0.0,
            pausa_del_destello: 0.0,
            vida: VIDA,
            embestidas: 0,
            toca_embestir: true,
            danio_al_nucleo: 0,
            acerto: false,
        }
    }

    pub fn actualizar(&mut self, presa: &mut Presa, delta: f32, sucesos: &mut Vec<Suceso>) {
        self.destello = (self.destello - delta).max(0.0);
        self.pausa_del_destello = (self.pausa_del_destello - delta).max(0.0);
        self.tiempo_total += delta;
        if presa.esta_atrapado(self.postura.lugar) && self.estado != Estado::Sobrecalentado {
            if self.estado != Estado::Embestida {
                self.velocidad = Vec3::ZERO;
                return;
            }
            self.sobrecalentarse(sucesos);
        }
        self.tiempo += delta;
        self.giro_del_rodillo += self.ritmo_del_rodillo() * delta;
        self.mover_el_nucleo(delta);
        self.decidir(presa, sucesos);
        self.moverse(presa, delta);
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Suceso> {
        let nucleo = self.nucleo_expuesto().then_some(self.apertura);
        let zona = self.postura.zona_que_toca(punto, radio, nucleo)?;
        let (danio, suceso) = match zona {
            Zona::Nucleo => (DANIO_AL_NUCLEO, Suceso::ImpactoEnJefe),
            Zona::Espalda => (DANIO_A_LA_ESPALDA, Suceso::ImpactoEnJefe),
            Zona::Blindaje => (DANIO_AL_BLINDAJE, Suceso::CascoBlindado),
        };
        self.vida = self.vida.saturating_sub(danio);
        if zona == Zona::Nucleo {
            self.cerrar_si_ya_basta(danio);
        }
        if self.vida == 0 {
            return Some(Suceso::JefeDerribado);
        }
        if zona != Zona::Blindaje && self.pausa_del_destello <= 0.0 {
            self.destello = DURACION_DEL_DESTELLO;
            self.pausa_del_destello = PAUSA_ENTRE_DESTELLOS;
        }
        Some(suceso)
    }

    pub fn anotar_embestida_acertada(&mut self) {
        self.acerto |= self.estado == Estado::Embestida;
    }

    pub fn toca(&self, punto: Vec3, radio: f32) -> bool {
        self.postura.toca(punto, radio)
    }

    pub fn lugar(&self) -> Vec3 {
        self.postura.lugar
    }

    pub fn blanco(&self) -> (Vec3, Vec3, f32) {
        if self.nucleo_expuesto() {
            let nucleo = self.postura.nucleo(self.apertura);
            (nucleo, self.velocidad, RADIO_DEL_NUCLEO)
        } else {
            (self.postura.lugar, self.velocidad, RADIO_DEL_CASCO)
        }
    }

    pub fn nucleo_expuesto(&self) -> bool {
        self.apertura >= NUCLEO_EXPUESTO && self.danio_al_nucleo < TOPE_POR_APERTURA
    }

    pub fn destella(&self) -> bool {
        self.destello > 0.0
    }

    pub fn vida_restante(&self) -> f32 {
        self.vida as f32 / VIDA as f32
    }

    #[cfg(test)]
    pub fn estado(&self) -> Estado {
        self.estado
    }

    #[cfg(test)]
    pub fn rumbo(&self) -> Vec3 {
        self.rumbo
    }

    fn pasar_a(&mut self, estado: Estado) {
        self.estado = estado;
        self.tiempo = 0.0;
    }

    fn cerrar_si_ya_basta(&mut self, danio: u32) {
        self.danio_al_nucleo += danio;
        let cierre = DURACION_DEL_CALOR - TIEMPO_DE_APERTURA;
        if self.danio_al_nucleo >= TOPE_POR_APERTURA && self.tiempo < cierre {
            self.tiempo = cierre;
        }
    }

    fn sobrecalentarse(&mut self, sucesos: &mut Vec<Suceso>) {
        self.embestidas = 0;
        self.danio_al_nucleo = 0;
        self.pasar_a(Estado::Sobrecalentado);
        sucesos.push(Suceso::JefeSobrecalentado);
    }

    fn mover_el_nucleo(&mut self, delta: f32) {
        let abierto = self.estado == Estado::Sobrecalentado
            && self.tiempo < DURACION_DEL_CALOR - TIEMPO_DE_APERTURA;
        let paso = delta / TIEMPO_DE_APERTURA;
        self.apertura = (self.apertura + if abierto { paso } else { -paso }).clamp(0.0, 1.0);
    }

    fn decidir(&mut self, presa: &mut Presa, sucesos: &mut Vec<Suceso>) {
        let hacia = presa.lugar - self.postura.lugar;
        match self.estado {
            Estado::Llegada if hacia.length() < LLEGADA_A_TIRO => self.pasar_a(Estado::Acecho),
            Estado::Acecho => {
                let de_frente = self.rumbo.angle_between(hacia) < ANGULO_DE_ATAQUE;
                let a_tiro = de_frente && (CARRERILLA..LLEGADA_A_TIRO).contains(&hacia.length());
                let listo = self.tiempo >= DURACION_DEL_ACECHO && a_tiro;
                if !presa.hay_tregua && (listo || self.tiempo >= PACIENCIA) {
                    self.atacar(a_tiro, sucesos);
                }
            }
            Estado::Aviso if self.tiempo >= DURACION_DEL_AVISO => {
                self.pasar_a(Estado::Embestida);
                sucesos.push(Suceso::JefeEmbiste);
            }
            Estado::Embestida if self.termina_la_embestida(hacia) => {
                self.embestidas += u32::from(!self.acerto);
                self.acerto = false;
                if self.embestidas >= EMBESTIDAS_ANTES_DEL_CALOR {
                    self.sobrecalentarse(sucesos);
                } else {
                    self.pasar_a(Estado::Frenado);
                }
            }
            Estado::Frenado if self.tiempo >= DURACION_DEL_FRENADO => self.pasar_a(Estado::Acecho),
            Estado::Puas { lanzadas } if lanzadas >= SALVAS => self.pasar_a(Estado::Acecho),
            Estado::Puas { lanzadas }
                if self.tiempo >= AVISO_DE_LAS_PUAS + lanzadas as f32 * ENTRE_SALVAS =>
            {
                let costado = COSTADOS[lanzadas as usize % COSTADOS.len()];
                presa.tirar_en_abanico(
                    self.postura.al_mundo(costado),
                    PUAS_POR_SALVA,
                    ABERTURA_DEL_ABANICO,
                    RAPIDEZ_DE_LAS_PUAS,
                );
                sucesos.push(Suceso::JefeLanzaPuas);
                let lanzadas = lanzadas + 1;
                self.estado = Estado::Puas { lanzadas };
            }
            Estado::Sobrecalentado if self.tiempo >= DURACION_DEL_CALOR => {
                self.pasar_a(Estado::Acecho);
            }
            _ => {}
        }
    }

    fn atacar(&mut self, con_carrerilla: bool, sucesos: &mut Vec<Suceso>) {
        if self.toca_embestir && con_carrerilla {
            sucesos.push(Suceso::JefeAcelera);
            self.pasar_a(Estado::Aviso);
            self.toca_embestir = false;
        } else {
            sucesos.push(Suceso::JefePreparaPuas);
            self.pasar_a(Estado::Puas { lanzadas: 0 });
            self.toca_embestir = true;
        }
    }

    fn termina_la_embestida(&self, hacia: Vec3) -> bool {
        let lugar = self.postura.lugar;
        let paso_de_largo = -self.rumbo.dot(hacia) > PASADA_DE_LARGO;
        let se_sale = lugar.with_y(0.0).length() > RADIO_DEL_CERCO && lugar.dot(self.rumbo) > 0.0;
        paso_de_largo || se_sale || self.tiempo >= EMBESTIDA_MAXIMA
    }

    fn ritmo_del_rodillo(&self) -> f32 {
        match self.estado {
            Estado::Aviso => 4.0 + 22.0 * (self.tiempo / DURACION_DEL_AVISO).min(1.0),
            Estado::Embestida => 26.0,
            Estado::Frenado => 9.0,
            Estado::Sobrecalentado => 5.0 * (1.0 - self.tiempo / DURACION_DEL_CALOR).max(0.0),
            _ => 4.0,
        }
    }
}
