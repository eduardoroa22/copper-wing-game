mod avisos;
mod guion;
mod guion_de_la_arena;
mod guion_de_la_incursion;
mod guion_de_los_ataques;
mod programa;
#[cfg(test)]
mod pruebas;
#[cfg(test)]
mod pruebas_de_gestos;
mod rotulos;

use glam::Vec2;

pub use self::guion::todas_las_frases;

use self::guion::{
    COSECHADORA, CULTIVOS, ENJAMBRE, FINAL, FUMIGADORES, Frase, SILOS, TRILLADOR, TUTORIAL,
};
use self::guion_de_la_arena::{CAMPO_DESPEJADO, LLEGADA, RUMBO_LIBRE};
use self::guion_de_la_incursion::{CAMARA, DIENTE_TRABADO, FUGA, INCURSION, SUCCION};
use self::programa::Programa;
use super::amenazas::Amenazas;
use super::sucesos::Suceso;
use super::transmisiones::Transmisiones;
use super::tunel::Tunel;
use crate::motor::{Entrada, Tecla};
use crate::utilidades::avance_entre;

const OLEADAS_CON_TUTORIAL: f32 = 10.0;
const OLEADAS_SIN_TUTORIAL: f32 = 2.5;
const ENJAMBRE_CON_TUTORIAL: f32 = 42.0;
const ENJAMBRE_SIN_TUTORIAL: f32 = 5.0;
const CULTIVOS_CON_TUTORIAL: f32 = 48.0;
const CULTIVOS_SIN_TUTORIAL: f32 = 12.0;
const FUMIGADORES_CON_TUTORIAL: f32 = 60.0;
const FUMIGADORES_SIN_TUTORIAL: f32 = 25.0;
const FUMIGADORES_EN_LOS_SILOS: f32 = 10.0;
const TRILLADOR_CON_TUTORIAL: f32 = 95.0;
const TRILLADOR_SIN_TUTORIAL: f32 = 60.0;
const ESPERA_TRAS_EL_TRILLADOR: f32 = 5.0;
const DURACION_DE_LOS_SILOS: f32 = 75.0;
const LLEGADA_DE_LA_COSECHADORA: f32 = 6.0;
const VELOCIDAD_EN_LOS_SILOS: f32 = 1.2;
const CAMBIO_DE_VELOCIDAD: f32 = 3.0;
pub const MOMENTO_DE_LOS_ROTULOS: f32 = 16.0;
const TECLA_PARA_REPETIR: Tecla = Tecla::Enter;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sector {
    Campos,
    Arena,
    Silos,
    Cosechadora,
    Incursion,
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
    programa: Programa,
    avisados: Vec<Suceso>,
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
            programa: Programa::default(),
            avisados: Vec::new(),
        }
    }

    pub fn actualizar(&mut self, delta: f32, mando: Mando) {
        self.tiempo += delta;
        self.decir_frases_pendientes(mando.transmisiones);
        self.programa
            .lanzar_pendientes(self.tiempo, mando.amenazas, mando.objetivo, mando.sucesos);
        match self.sector {
            Sector::Silos => mando.tunel.abrir(),
            Sector::Incursion => {}
            _ => mando.tunel.cerrar(),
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
        for suceso in sucesos {
            match suceso {
                Suceso::BocaAbierta => self.interrumpir_con(&SUCCION),
                Suceso::IncursionIniciada => self.entrar(Sector::Incursion),
                Suceso::CamaraDeCarga => self.interrumpir_con(&CAMARA),
                Suceso::CompuertaDeFuga => self.interrumpir_con(&FUGA),
                Suceso::EngranajeAtascado => self.intercalar(&DIENTE_TRABADO),
                Suceso::CosechadoraVencida => self.entrar(Sector::Final),
                Suceso::ArenaAbierta => self.interrumpir_con(&RUMBO_LIBRE),
                Suceso::ArenaDespejada => self.interrumpir_con(&CAMPO_DESPEJADO),
                Suceso::ArenaCerrada => self.entrar(Sector::Campos),
                _ => self.avisar_la_primera_vez(*suceso),
            }
        }
    }

    pub fn hay_oleadas(&self) -> bool {
        match self.sector {
            Sector::Campos => {
                self.tiempo >= self.segun_tutorial(OLEADAS_CON_TUTORIAL, OLEADAS_SIN_TUTORIAL)
            }
            Sector::Silos | Sector::Cosechadora => true,
            Sector::Arena | Sector::Incursion | Sector::Final => false,
        }
    }

    pub fn hay_siembra(&self) -> bool {
        self.sector == Sector::Campos
    }

    pub fn hay_fumigadores(&self) -> bool {
        match self.sector {
            Sector::Campos => {
                self.tiempo
                    >= self.segun_tutorial(FUMIGADORES_CON_TUTORIAL, FUMIGADORES_SIN_TUTORIAL)
            }
            Sector::Silos => self.tiempo >= FUMIGADORES_EN_LOS_SILOS,
            _ => false,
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
        self.programa = Programa::para(sector, self.con_tutorial);
        match sector {
            Sector::Campos => {
                if self.con_tutorial {
                    self.programar(0.0, &TUTORIAL);
                }
                let enjambre = self.segun_tutorial(ENJAMBRE_CON_TUTORIAL, ENJAMBRE_SIN_TUTORIAL);
                let trillador = self.segun_tutorial(TRILLADOR_CON_TUTORIAL, TRILLADOR_SIN_TUTORIAL);
                let cultivos = self.segun_tutorial(CULTIVOS_CON_TUTORIAL, CULTIVOS_SIN_TUTORIAL);
                let fumigadores =
                    self.segun_tutorial(FUMIGADORES_CON_TUTORIAL, FUMIGADORES_SIN_TUTORIAL);
                self.programar(enjambre, &ENJAMBRE);
                self.programar(cultivos, &CULTIVOS);
                self.programar(fumigadores, &FUMIGADORES);
                self.programar(trillador, &TRILLADOR);
            }
            Sector::Arena => self.programar(0.0, &LLEGADA),
            Sector::Silos => self.programar(0.0, &SILOS),
            Sector::Cosechadora => self.programar(0.0, &COSECHADORA),
            Sector::Incursion => self.programar(0.0, &INCURSION),
            Sector::Final => self.programar(0.0, &FINAL),
        }
        self.frases.sort_by(|una, otra| una.0.total_cmp(&otra.0));
    }

    fn interrumpir_con(&mut self, bloque: &'static [Frase]) {
        self.frases.truncate(self.dichas);
        self.programar(self.tiempo, bloque);
    }

    fn intercalar(&mut self, bloque: &'static [Frase]) {
        self.programar(self.tiempo, bloque);
        self.frases[self.dichas..].sort_by(|una, otra| una.0.total_cmp(&otra.0));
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
            transmisiones.decir(frase.gesto, frase.texto);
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
}
