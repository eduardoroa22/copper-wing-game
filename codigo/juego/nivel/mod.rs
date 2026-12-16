mod aguamansa;
mod avisos;
mod guion;
mod guion_de_aguamansa;
mod guion_de_la_arena;
mod guion_de_la_drenadora;
mod guion_de_la_incursion;
mod guion_de_los_ataques;
mod guion_del_asedio;
mod guion_del_rescate;
mod guion_del_trillador;
mod itinerario;
mod programa;
mod programa_de_aguamansa;
mod programa_de_verdeluz;
#[cfg(test)]
mod pruebas;
#[cfg(test)]
mod pruebas_de_gestos;
mod rotulos;
mod verdeluz;

use glam::Vec2;

pub use self::aguamansa::Aguamansa;
pub use self::guion::todas_las_frases;

use self::guion::Frase;
use self::guion_de_la_arena::{CAMPO_DESPEJADO, RUMBO_LIBRE};
use self::guion_de_la_incursion::{CAMARA, DIENTE_TRABADO, FUGA, SUCCION};
use self::guion_del_trillador::TRILLADOR;
pub use self::itinerario::Itinerario;
use self::itinerario::Presencias;
use self::programa::Programa;
pub use self::verdeluz::Verdeluz;
use super::amenazas::Amenazas;
use super::sucesos::Suceso;
use super::transmisiones::Transmisiones;
use super::tunel::Tunel;
use crate::motor::{Entrada, Tecla};

const ESPERA_TRAS_LA_ARENA: f32 = 5.0;
pub const MOMENTO_DE_LOS_ROTULOS: f32 = 16.0;
const TECLA_PARA_TERMINAR: Tecla = Tecla::Enter;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sector {
    Campos,
    Arena,
    Silos,
    Cosechadora,
    Incursion,
    Final,
    Espejos,
    Esclusas,
    Laguna,
}

pub struct Mando<'a> {
    pub amenazas: &'a mut Amenazas,
    pub transmisiones: &'a mut Transmisiones,
    pub tunel: &'a mut Tunel,
    pub objetivo: Vec2,
    pub sucesos: &'a mut Vec<Suceso>,
}

pub struct Nivel {
    itinerario: &'static dyn Itinerario,
    sector: Sector,
    tiempo: f32,
    con_tutorial: bool,
    frases: Vec<(f32, &'static Frase)>,
    dichas: usize,
    vuelta_al_riel: Option<f32>,
    programa: Programa,
    avisados: Vec<Suceso>,
}

impl Nivel {
    pub fn de(itinerario: &'static dyn Itinerario, con_tutorial: bool) -> Self {
        let mut nivel = Self::en_blanco(itinerario, con_tutorial);
        nivel.entrar(itinerario.primer_sector());
        nivel
    }

    pub fn desde(sector: Sector) -> Self {
        Self::en_el_sector(&Verdeluz, sector)
    }

    pub fn repetir_desde(&self, sector: Sector) -> Self {
        Self::en_el_sector(self.itinerario, sector)
    }

    fn en_el_sector(itinerario: &'static dyn Itinerario, sector: Sector) -> Self {
        let mut nivel = Self::en_blanco(itinerario, false);
        nivel.entrar(sector);
        nivel
    }

    fn en_blanco(itinerario: &'static dyn Itinerario, con_tutorial: bool) -> Self {
        Self {
            itinerario,
            sector: itinerario.primer_sector(),
            tiempo: 0.0,
            con_tutorial,
            frases: Vec::new(),
            dichas: 0,
            vuelta_al_riel: None,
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
        if self.sector == Sector::Arena {
            self.volver_al_riel(delta);
        }
        let relevo = self
            .itinerario
            .relevo(self.sector, self.tiempo, self.con_tutorial);
        if let Some(siguiente) = relevo {
            self.entrar(siguiente);
        }
    }

    pub fn anotar(&mut self, sucesos: &[Suceso]) {
        for suceso in sucesos {
            match suceso {
                Suceso::BocaAbierta => self.interrumpir_con(&SUCCION),
                Suceso::IncursionIniciada => self.entrar(Sector::Incursion),
                Suceso::CamaraDeCarga => self.interrumpir_con(&CAMARA),
                Suceso::CompuertaDeFuga => self.interrumpir_con(&FUGA),
                Suceso::EngranajeAtascado => self.intercalar(&DIENTE_TRABADO),
                Suceso::CosechadoraVencida | Suceso::DrenadoraVencida => {
                    self.entrar(Sector::Final);
                }
                Suceso::ArenaAbierta if self.sector == Sector::Arena => {
                    self.interrumpir_con(&RUMBO_LIBRE);
                }
                Suceso::ArenaDespejada => self.interrumpir_con(&CAMPO_DESPEJADO),
                Suceso::ArenaCerrada => self.vuelta_al_riel = Some(ESPERA_TRAS_LA_ARENA),
                Suceso::JefeAparece => self.interrumpir_con(&TRILLADOR),
                _ => self.avisar_la_primera_vez(*suceso),
            }
        }
    }

    pub fn itinerario(&self) -> &'static dyn Itinerario {
        self.itinerario
    }

    pub fn tema(&self) -> &'static str {
        self.itinerario.tema(self.sector)
    }

    pub fn hay_oleadas(&self) -> bool {
        self.presencias().oleadas
    }

    pub fn hay_siembra(&self) -> bool {
        self.presencias().siembra
    }

    pub fn hay_minas(&self) -> bool {
        self.presencias().minas
    }

    pub fn hay_fumigadores(&self) -> bool {
        self.presencias().fumigadores
    }

    fn presencias(&self) -> Presencias {
        self.itinerario
            .presencias(self.sector, self.tiempo, self.con_tutorial)
    }

    pub fn factor_de_velocidad(&self) -> f32 {
        self.itinerario
            .factor_de_velocidad(self.sector, self.tiempo)
    }

    pub fn esta_terminado(&self) -> bool {
        self.sector == Sector::Final
    }

    pub fn pide_el_mapa(&self, entrada: &Entrada) -> bool {
        self.muestra_los_resultados() && entrada.fue_pulsada(TECLA_PARA_TERMINAR)
    }

    pub fn sector(&self) -> Sector {
        self.sector
    }

    fn volver_al_riel(&mut self, delta: f32) {
        let Some(espera) = &mut self.vuelta_al_riel else {
            return;
        };
        *espera -= delta;
        if *espera <= 0.0 {
            self.entrar(self.itinerario.sector_tras_la_arena());
        }
    }

    fn entrar(&mut self, sector: Sector) {
        self.sector = sector;
        self.tiempo = 0.0;
        self.frases.clear();
        self.dichas = 0;
        self.programa = Programa::con(self.itinerario.programa(sector, self.con_tutorial));
        for (momento, bloque) in self.itinerario.dialogos(sector, self.con_tutorial) {
            self.programar(momento, bloque);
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

    pub fn callar(&mut self) {
        self.frases.clear();
        self.dichas = 0;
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
}
