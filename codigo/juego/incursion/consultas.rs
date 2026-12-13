use glam::{Mat4, Vec2};

use super::contrato::{
    ActoInterior, AmbienteTermico, DURACION_DE_SUCCION, FRENADA_DE_ACTO, LIMITE_DE_LA_CAMARA,
    LIMITE_DE_LA_FUGA, LIMITE_DEL_CONDUCTO, TERMICO_DE_LA_CAMARA, TERMICO_DE_LA_FUGA,
    TERMICO_DEL_CONDUCTO, TERMICO_NEUTRO, TOPE_DE_AVANCE_EN_EL_CONDUCTO, VELOCIDAD_DE_FUGA,
    VELOCIDAD_EN_LA_CAMARA,
};
use super::maquina::Incursion;
use super::succion::tiron_de_la_succion;
use crate::juego::nave::LIMITE_DEL_CAMPO;
use crate::juego::paredes::Paredes;
use crate::juego::tunel::PERFIL_CONDUCTO;
use crate::motor::{Escena, Secuestro};
use crate::utilidades::avance_entre;

const HOLGURA_ANTES_DE_LA_BOCA: f32 = 2.0;
const EXTRA_DE_AVANCE_EN_SUCCION: f32 = 0.5;
const CAMPO_EXTRA_EN_SUCCION: f32 = 10.0;
const CAMPO_EXTRA_EN_EL_CONDUCTO: f32 = 2.0;
const CAMPO_EXTRA_EN_LA_CAMARA: f32 = -2.0;
const CAMPO_EXTRA_EN_LA_FUGA: f32 = 20.0;
const LINEAS_EN_SUCCION: (f32, f32) = (0.35, 0.55);
const LINEAS_EN_EL_CONDUCTO: f32 = 0.15;
const LINEAS_EN_LA_FUGA: f32 = 0.85;
const TEMBLOR_EN_SUCCION: (f32, f32) = (0.15, 0.45);
const TEMBLOR_EN_LA_FUGA: f32 = 0.14;
const CALOR_DEL_CONDUCTO: f32 = 1.0;
const CALOR_DE_LA_CAMARA: f32 = 0.8;
const CALOR_DE_LA_FUGA: f32 = 0.45;

impl Incursion {
    pub fn acto(&self) -> ActoInterior {
        self.acto
    }

    pub fn en_interior(&self) -> bool {
        matches!(
            self.acto,
            ActoInterior::Conducto | ActoInterior::Camara | ActoInterior::Fuga
        )
    }

    pub fn protege_a_la_nave(&self) -> bool {
        self.acto == ActoInterior::Succion
    }

    pub fn avance_de_la_succion(&self) -> f32 {
        match self.acto {
            ActoInterior::Succion => (self.tiempo_en_acto / DURACION_DE_SUCCION).min(1.0),
            _ => 0.0,
        }
    }

    pub fn pide_segadores(&self) -> bool {
        self.acto == ActoInterior::Camara && self.camara.pide_segadores()
    }

    pub fn vida_de_reguladores(&self) -> f32 {
        match self.acto {
            ActoInterior::Camara => self.camara.fraccion_restante(),
            _ => 0.0,
        }
    }

    pub fn ajustar_avance(&self, base: f32) -> f32 {
        let frenada = avance_entre(self.tiempo_en_acto, 0.0, FRENADA_DE_ACTO);
        match self.acto {
            ActoInterior::Inactivo => base,
            ActoInterior::Succion => {
                let avance = self.avance_de_la_succion();
                base * (1.0 + EXTRA_DE_AVANCE_EN_SUCCION * avance * avance)
            }
            ActoInterior::Conducto => base.min(TOPE_DE_AVANCE_EN_EL_CONDUCTO),
            ActoInterior::Camara => base + (VELOCIDAD_EN_LA_CAMARA - base) * frenada,
            ActoInterior::Fuga => base + (base.max(VELOCIDAD_DE_FUGA) - base) * frenada,
        }
    }

    pub fn campo_visual_extra(&self) -> f32 {
        match self.acto {
            ActoInterior::Inactivo => 0.0,
            ActoInterior::Succion => CAMPO_EXTRA_EN_SUCCION * self.avance_de_la_succion(),
            ActoInterior::Conducto => CAMPO_EXTRA_EN_EL_CONDUCTO,
            ActoInterior::Camara => CAMPO_EXTRA_EN_LA_CAMARA,
            ActoInterior::Fuga => CAMPO_EXTRA_EN_LA_FUGA * self.arranque(),
        }
    }

    pub fn lineas_de_velocidad(&self) -> f32 {
        let (desde, hasta) = LINEAS_EN_SUCCION;
        match self.acto {
            ActoInterior::Succion => desde + (hasta - desde) * self.avance_de_la_succion(),
            ActoInterior::Conducto => LINEAS_EN_EL_CONDUCTO,
            ActoInterior::Fuga => LINEAS_EN_LA_FUGA * self.arranque(),
            ActoInterior::Inactivo | ActoInterior::Camara => 0.0,
        }
    }

    pub fn temblor(&self) -> f32 {
        let (desde, hasta) = TEMBLOR_EN_SUCCION;
        match self.acto {
            ActoInterior::Succion => desde + (hasta - desde) * self.avance_de_la_succion(),
            ActoInterior::Fuga => TEMBLOR_EN_LA_FUGA,
            _ => 0.0,
        }
    }

    pub fn ambiente_termico(&self) -> AmbienteTermico {
        match self.acto {
            ActoInterior::Conducto => TERMICO_DEL_CONDUCTO,
            ActoInterior::Camara => TERMICO_DE_LA_CAMARA,
            ActoInterior::Fuga => TERMICO_DE_LA_FUGA,
            ActoInterior::Inactivo | ActoInterior::Succion => TERMICO_NEUTRO,
        }
    }

    pub fn calor_del_ambiente(&self) -> f32 {
        match self.acto {
            ActoInterior::Conducto => CALOR_DEL_CONDUCTO,
            ActoInterior::Camara => CALOR_DE_LA_CAMARA,
            ActoInterior::Fuga => CALOR_DE_LA_FUGA,
            ActoInterior::Inactivo | ActoInterior::Succion => 0.0,
        }
    }

    pub fn limite_de_vuelo(&self) -> Vec2 {
        match self.acto {
            ActoInterior::Conducto => LIMITE_DEL_CONDUCTO,
            ActoInterior::Camara => LIMITE_DE_LA_CAMARA,
            ActoInterior::Fuga => LIMITE_DE_LA_FUGA,
            ActoInterior::Inactivo | ActoInterior::Succion => LIMITE_DEL_CAMPO,
        }
    }

    pub fn paredes_de_la_boca(&self) -> Option<Paredes> {
        let holgura = HOLGURA_ANTES_DE_LA_BOCA
            + (1.0 - HOLGURA_ANTES_DE_LA_BOCA) * self.avance_de_la_succion();
        (self.acto == ActoInterior::Succion)
            .then(|| Paredes::nuevas(PERFIL_CONDUCTO.radio * holgura))
    }

    pub fn deriva_de_succion(&self, posicion: Vec2) -> Vec2 {
        tiron_de_la_succion(posicion, self.avance_de_la_succion().sqrt())
    }

    pub fn apertura_de_salida(&self) -> f32 {
        match self.acto {
            ActoInterior::Fuga => self.fuga.apertura_de_salida(),
            _ => 0.0,
        }
    }

    pub fn velo_de_transicion(&self) -> [f32; 4] {
        self.destello.velo()
    }

    pub fn secuestro_activo(&self) -> Option<Secuestro> {
        self.aviso.secuestro()
    }

    pub fn escribir_aviso(&self, escena: &mut Escena) {
        self.aviso.escribir(escena);
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.succion.ajustar_densidad(densidad);
        self.fuga.ajustar_densidad(densidad);
    }

    pub fn piezas_succionadas(&self, semillas: bool) -> impl Iterator<Item = Mat4> + '_ {
        self.succion.transformaciones(semillas)
    }

    fn arranque(&self) -> f32 {
        avance_entre(self.tiempo_en_acto, 0.0, FRENADA_DE_ACTO)
    }
}
