mod guion;
#[cfg(test)]
mod pruebas;

use glam::Vec2;

use self::guion::{
    AVISO_FINAL, AYUDA_PARA_REPETIR, COBRE_DERRIBADA, COSECHADORA, ENJAMBRE, FINAL, Frase,
    NIVEL_COMPLETADO, SILOS, TITULO_DE_CAMPOS, TITULO_DE_COSECHADORA, TITULO_DE_SILOS, TRILLADOR,
    TUTORIAL,
};
use super::amenazas::Amenazas;
use super::sucesos::Suceso;
use super::transmisiones::Transmisiones;
use super::tunel::Tunel;
use crate::motor::{Entrada, Escena, Tecla, Texto};
use crate::utilidades::avance_entre;

const OLEADAS_CON_TUTORIAL: f32 = 10.0;
const OLEADAS_SIN_TUTORIAL: f32 = 2.5;
const ENJAMBRE_CON_TUTORIAL: f32 = 42.0;
const ENJAMBRE_SIN_TUTORIAL: f32 = 5.0;
const TRILLADOR_CON_TUTORIAL: f32 = 70.0;
const TRILLADOR_SIN_TUTORIAL: f32 = 40.0;
const ESPERA_TRAS_EL_TRILLADOR: f32 = 5.0;
const DURACION_DE_LOS_SILOS: f32 = 60.0;
const LLEGADA_DE_LA_COSECHADORA: f32 = 6.0;
const VELOCIDAD_EN_LOS_SILOS: f32 = 1.2;
const CAMBIO_DE_VELOCIDAD: f32 = 3.0;
const DURACION_DEL_TITULO: f32 = 4.0;
const MOMENTO_DEL_AVISO: f32 = 10.0;
const MOMENTO_DE_LOS_ROTULOS: f32 = 13.0;
const TECLA_PARA_REPETIR: Tecla = Tecla::Enter;
const COLOR_DEL_TITULO: [f32; 3] = [0.95, 0.6, 0.3];
const COLOR_DE_ALARMA: [f32; 4] = [1.0, 0.16, 0.1, 1.0];
const COLOR_DE_VICTORIA: [f32; 4] = [1.0, 0.82, 0.3, 1.0];
const COLOR_DE_AYUDA: [f32; 4] = [0.85, 0.85, 0.85, 1.0];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sector {
    Campos,
    Silos,
    Cosechadora,
    Final,
}

pub struct Mando<'a> {
    pub amenazas: &'a mut Amenazas,
    pub transmisiones: &'a mut Transmisiones,
    pub tunel: &'a mut Tunel,
    pub objetivo: Vec2,
    pub sucesos: &'a mut Vec<Suceso>,
}

pub struct Nivel {
    sector: Sector,
    tiempo: f32,
    con_tutorial: bool,
    frases: Vec<(f32, &'static Frase)>,
    dichas: usize,
    trillador_convocado: bool,
    espera_tras_el_trillador: Option<f32>,
    cosechadora_convocada: bool,
}

impl Nivel {
    pub fn nuevo(con_tutorial: bool) -> Self {
        let mut nivel = Self::en_blanco(con_tutorial);
        nivel.entrar(Sector::Campos);
        nivel
    }

    pub fn desde(sector: Sector) -> Self {
        let mut nivel = Self::en_blanco(false);
        nivel.entrar(sector);
        nivel
    }

    fn en_blanco(con_tutorial: bool) -> Self {
        Self {
            sector: Sector::Campos,
            tiempo: 0.0,
            con_tutorial,
            frases: Vec::new(),
            dichas: 0,
            trillador_convocado: false,
            espera_tras_el_trillador: None,
            cosechadora_convocada: false,
        }
    }

    pub fn actualizar(&mut self, delta: f32, mando: Mando) {
        self.tiempo += delta;
        self.decir_frases_pendientes(mando.transmisiones);
        if self.sector == Sector::Silos {
            mando.tunel.abrir();
        } else {
            mando.tunel.cerrar();
        }
        match self.sector {
            Sector::Campos => self.dirigir_los_campos(delta, mando),
            Sector::Silos if self.tiempo >= DURACION_DE_LOS_SILOS => {
                self.entrar(Sector::Cosechadora);
            }
            Sector::Cosechadora
                if !self.cosechadora_convocada && self.tiempo >= LLEGADA_DE_LA_COSECHADORA =>
            {
                self.cosechadora_convocada = true;
                mando.amenazas.convocar_cosechadora(mando.sucesos);
            }
            _ => {}
        }
    }

    pub fn anotar(&mut self, sucesos: &[Suceso]) {
        let vencio_al_trillador = sucesos.contains(&Suceso::JefeDerribado);
        if self.sector == Sector::Campos && vencio_al_trillador {
            self.espera_tras_el_trillador = Some(ESPERA_TRAS_EL_TRILLADOR);
        }
        if sucesos.contains(&Suceso::CosechadoraVencida) {
            self.entrar(Sector::Final);
        }
    }

    pub fn hay_oleadas(&self) -> bool {
        match self.sector {
            Sector::Campos => {
                self.tiempo >= self.segun_tutorial(OLEADAS_CON_TUTORIAL, OLEADAS_SIN_TUTORIAL)
            }
            Sector::Silos | Sector::Cosechadora => true,
            Sector::Final => false,
        }
    }

    pub fn factor_de_velocidad(&self) -> f32 {
        let cambio = avance_entre(self.tiempo, 0.0, CAMBIO_DE_VELOCIDAD);
        let extra = VELOCIDAD_EN_LOS_SILOS - 1.0;
        match self.sector {
            Sector::Silos => 1.0 + extra * cambio,
            Sector::Cosechadora => VELOCIDAD_EN_LOS_SILOS - extra * cambio,
            _ => 1.0,
        }
    }

    pub fn esta_terminado(&self) -> bool {
        self.sector == Sector::Final
    }

    pub fn pide_reinicio(&self, entrada: &Entrada) -> bool {
        self.esta_terminado()
            && self.tiempo >= MOMENTO_DE_LOS_ROTULOS
            && entrada.fue_pulsada(TECLA_PARA_REPETIR)
    }

    pub fn sector(&self) -> Sector {
        self.sector
    }

    pub fn escribir(&self, escena: &mut Escena, puntos: u32, esta_derribada: bool) {
        if let Some(titulo) = self.titulo()
            && self.tiempo < DURACION_DEL_TITULO
        {
            let opacidad =
                1.0 - avance_entre(self.tiempo, DURACION_DEL_TITULO - 1.0, DURACION_DEL_TITULO);
            let [rojo, verde, azul] = COLOR_DEL_TITULO;
            let color = [rojo, verde, azul, opacidad];
            escena.escribir(Texto::centrado(titulo, Vec2::new(0.0, 0.55), 0.07, color));
        }
        if esta_derribada {
            escena.escribir(Texto::centrado(
                COBRE_DERRIBADA,
                Vec2::new(0.0, 0.2),
                0.11,
                COLOR_DE_ALARMA,
            ));
        }
        if !self.esta_terminado() {
            return;
        }
        if self.tiempo >= MOMENTO_DEL_AVISO {
            escena.escribir(Texto::centrado(
                AVISO_FINAL,
                Vec2::new(0.0, 0.62),
                0.05,
                COLOR_DE_ALARMA,
            ));
        }
        if self.tiempo >= MOMENTO_DE_LOS_ROTULOS {
            let marcador = format!("PUNTOS: {puntos}");
            escena.escribir(Texto::centrado(
                NIVEL_COMPLETADO,
                Vec2::new(0.0, 0.2),
                0.13,
                COLOR_DE_VICTORIA,
            ));
            escena.escribir(Texto::centrado(
                &marcador,
                Vec2::new(0.0, 0.02),
                0.06,
                COLOR_DE_VICTORIA,
            ));
            escena.escribir(Texto::centrado(
                AYUDA_PARA_REPETIR,
                Vec2::new(0.0, -0.12),
                0.04,
                COLOR_DE_AYUDA,
            ));
        }
    }

    fn dirigir_los_campos(&mut self, delta: f32, mando: Mando) {
        let momento = self.segun_tutorial(TRILLADOR_CON_TUTORIAL, TRILLADOR_SIN_TUTORIAL);
        if !self.trillador_convocado && self.tiempo >= momento {
            self.trillador_convocado = true;
            mando
                .amenazas
                .convocar_trillador(mando.objetivo, mando.sucesos);
        }
        if let Some(espera) = &mut self.espera_tras_el_trillador {
            *espera -= delta;
            if *espera <= 0.0 {
                self.entrar(Sector::Silos);
            }
        }
    }

    fn entrar(&mut self, sector: Sector) {
        self.sector = sector;
        self.tiempo = 0.0;
        self.frases.clear();
        self.dichas = 0;
        match sector {
            Sector::Campos => {
                if self.con_tutorial {
                    self.programar(0.0, &TUTORIAL);
                }
                let enjambre = self.segun_tutorial(ENJAMBRE_CON_TUTORIAL, ENJAMBRE_SIN_TUTORIAL);
                let trillador = self.segun_tutorial(TRILLADOR_CON_TUTORIAL, TRILLADOR_SIN_TUTORIAL);
                self.programar(enjambre, &ENJAMBRE);
                self.programar(trillador, &TRILLADOR);
            }
            Sector::Silos => self.programar(0.0, &SILOS),
            Sector::Cosechadora => self.programar(0.0, &COSECHADORA),
            Sector::Final => self.programar(0.0, &FINAL),
        }
        self.frases.sort_by(|una, otra| una.0.total_cmp(&otra.0));
    }

    fn programar(&mut self, inicio: f32, bloque: &'static [Frase]) {
        self.frases
            .extend(bloque.iter().map(|frase| (inicio + frase.momento, frase)));
    }

    fn decir_frases_pendientes(&mut self, transmisiones: &mut Transmisiones) {
        while let Some((momento, frase)) = self.frases.get(self.dichas) {
            if *momento > self.tiempo {
                break;
            }
            transmisiones.decir(frase.hablante, frase.texto);
            self.dichas += 1;
        }
    }

    fn segun_tutorial(&self, con_tutorial: f32, sin_tutorial: f32) -> f32 {
        if self.con_tutorial {
            con_tutorial
        } else {
            sin_tutorial
        }
    }

    fn titulo(&self) -> Option<&'static str> {
        match self.sector {
            Sector::Campos => Some(TITULO_DE_CAMPOS),
            Sector::Silos => Some(TITULO_DE_SILOS),
            Sector::Cosechadora => Some(TITULO_DE_COSECHADORA),
            Sector::Final => None,
        }
    }
}
