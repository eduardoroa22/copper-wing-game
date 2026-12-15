use super::boca::Boca;
use super::gestos::{
    COLOR_DE_BRUJULA, COLOR_DE_BRUJULA_CONTENTA, COLOR_DE_BRUJULA_EN_ALARMA, Gesto, GestoDeBrujula,
};
use super::radio::escribir_transmision;
use super::sucesos::Suceso;
use crate::motor::Escena;

const DESCANSO_ENTRE_LINEAS: f32 = 9.0;
const DURACION_MINIMA: f32 = 2.0;
const DURACION_MAXIMA: f32 = 5.0;
const DURACION_BASE: f32 = 1.2;
const DURACION_POR_LETRA: f32 = 0.06;
const MARGEN_PARA_ENLAZAR: f32 = 0.6;
const LINEA_DE_SEMILLA: &str = "¡Semilla dorada! Germinación estimada: 98 %.";
const LINEA_DE_SOBRECALENTAMIENTO: &str =
    "Temperatura del cañón: como el verano del 19. Suelta el gatillo.";
const LINEA_DE_BIDON: &str = "Combustible de tractor. Octanaje dudoso, pero el cañón lo agradece.";
const LINEA_DEL_BANCO_DE_NIEBLA: &str = "Banco de niebla. Fíate de las luces.";
const LINEA_DE_LA_VIGA: &str = "Viga suelta al frente: 3,2 toneladas de acero templado. Esquívala.";
const LINEA_DE_GRAN_COSECHA: &str =
    "Otra cosecha en grupo. Lo anoto en el registro de la cooperativa.";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hablante {
    Brujula,
    Ro,
    Mateo,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Semblante {
    pub gesto: Gesto,
    pub anterior: Option<Gesto>,
    pub tiempo: f32,
    pub reloj: f32,
    pub boca: Boca,
}

#[derive(Default)]
pub struct Transmisiones {
    linea: Option<(Gesto, &'static str)>,
    anterior: Option<Gesto>,
    reciente: Option<Gesto>,
    desde_la_ultima: f32,
    duracion: f32,
    tiempo_en_pantalla: f32,
    descanso: f32,
    reloj: f32,
    grandes_cosechas: u32,
}

impl Transmisiones {
    pub fn decir(&mut self, gesto: Gesto, texto: &'static str) {
        let previo = self.linea.map(|(gesto, _)| gesto).or(self.reciente);
        self.anterior =
            previo.filter(|previo| previo.hablante() == gesto.hablante() && *previo != gesto);
        self.linea = Some((gesto, texto));
        self.reciente = None;
        self.tiempo_en_pantalla = 0.0;
        let letras = texto.chars().count() as f32;
        self.duracion =
            (DURACION_BASE + DURACION_POR_LETRA * letras).clamp(DURACION_MINIMA, DURACION_MAXIMA);
    }

    pub fn reaccionar(&mut self, sucesos: &[Suceso]) {
        if sucesos.contains(&Suceso::GranCosecha) {
            self.grandes_cosechas += 1;
            if self.grandes_cosechas == 1 {
                return;
            }
        }
        if self.linea.is_some() || self.descanso > 0.0 {
            return;
        }
        if let Some((texto, animo)) = sucesos.iter().find_map(linea_para) {
            self.decir(Gesto::Brujula(GestoDeBrujula::del_animo(animo)), texto);
        }
    }

    pub fn actualizar(&mut self, delta: f32) {
        self.reloj += delta;
        self.descanso = (self.descanso - delta).max(0.0);
        self.desde_la_ultima += delta;
        if self.desde_la_ultima > MARGEN_PARA_ENLAZAR {
            self.reciente = None;
        }
        let Some((gesto, _)) = self.linea else {
            return;
        };
        self.tiempo_en_pantalla += delta;
        if self.tiempo_en_pantalla >= self.duracion {
            self.linea = None;
            self.reciente = Some(gesto);
            self.desde_la_ultima = 0.0;
            self.descanso = DESCANSO_ENTRE_LINEAS;
        }
    }

    pub fn semblante(&self) -> Option<Semblante> {
        self.linea.map(|(gesto, texto)| Semblante {
            gesto,
            anterior: self.anterior,
            tiempo: self.tiempo_en_pantalla,
            reloj: self.reloj,
            boca: Boca::al_decir(texto, self.tiempo_en_pantalla, self.duracion),
        })
    }

    pub fn escribir(&self, escena: &mut Escena) {
        let Some((gesto, texto)) = self.linea else {
            return;
        };
        let nombre = match gesto.hablante() {
            Hablante::Brujula => "BRÚJULA",
            Hablante::Ro => "RO",
            Hablante::Mateo => "MATEO",
        };
        escribir_transmision(escena, nombre, texto, gesto.color());
    }
}

fn linea_para(suceso: &Suceso) -> Option<(&'static str, [f32; 3])> {
    match suceso {
        Suceso::SemillaRecogida => Some((LINEA_DE_SEMILLA, COLOR_DE_BRUJULA_CONTENTA)),
        Suceso::Sobrecalentamiento => {
            Some((LINEA_DE_SOBRECALENTAMIENTO, COLOR_DE_BRUJULA_EN_ALARMA))
        }
        Suceso::BidonRecogido => Some((LINEA_DE_BIDON, COLOR_DE_BRUJULA_CONTENTA)),
        Suceso::BancoDeNiebla => Some((LINEA_DEL_BANCO_DE_NIEBLA, COLOR_DE_BRUJULA)),
        Suceso::ChatarraAvisa => Some((LINEA_DE_LA_VIGA, COLOR_DE_BRUJULA_EN_ALARMA)),
        Suceso::GranCosecha => Some((LINEA_DE_GRAN_COSECHA, COLOR_DE_BRUJULA_CONTENTA)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "pruebas_de_transmisiones.rs"]
mod pruebas;
