use glam::Vec2;

use crate::juego::proyectiles::Proyectiles;
use crate::juego::recolectables::Recolectables;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;

pub const DURACION_DE_SUCCION: f32 = 9.5;
pub const DURACION_DEL_CONDUCTO: f32 = 38.0;
pub const DURACION_DE_LA_FUGA: f32 = 15.0;
pub const ANTICIPO_DE_LA_CAMARA: f32 = 4.3;
pub const ESPERA_SIN_REGULADORES: f32 = 4.0;
pub const LIMITE_DEL_CONDUCTO: Vec2 = Vec2::new(22.0, 14.0);
pub const LIMITE_DE_LA_CAMARA: Vec2 = Vec2::new(34.0, 20.0);
pub const LIMITE_DE_LA_FUGA: Vec2 = Vec2::new(25.0, 16.0);
pub const BOMBAS_MINIMAS_EN_INCURSION: u32 = 2;
pub const CASCO_MINIMO_EN_INCURSION: u32 = 3;
pub const VELOCIDAD_EN_LA_CAMARA: f32 = 22.0;
pub const VELOCIDAD_DE_FUGA: f32 = 150.0;
pub const TOPE_DE_AVANCE_EN_EL_CONDUCTO: f32 = 150.0;
pub const FRENADA_DE_ACTO: f32 = 1.5;
pub const TERMICO_NEUTRO: AmbienteTermico = AmbienteTermico {
    factor_de_enfriamiento: 1.0,
    calor_minimo: 0.0,
};
pub const TERMICO_DEL_CONDUCTO: AmbienteTermico = TERMICO_NEUTRO;
pub const TERMICO_DE_LA_CAMARA: AmbienteTermico = TERMICO_NEUTRO;
pub const TERMICO_DE_LA_FUGA: AmbienteTermico = TERMICO_NEUTRO;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActoInterior {
    Inactivo,
    Succion,
    Conducto,
    Camara,
    Fuga,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AmbienteTermico {
    pub factor_de_enfriamiento: f32,
    pub calor_minimo: f32,
}

pub struct PasoDeIncursion<'a> {
    pub delta: f32,
    pub velocidad_de_avance: f32,
    pub posicion_de_nave: Vec2,
    pub trampa: Option<Trampa>,
    pub disparos: &'a mut Proyectiles,
    pub recolectables: &'a mut Recolectables,
    pub sucesos: &'a mut Vec<Suceso>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ChoqueInterior {
    pub alejamiento: Vec2,
    pub es_roce: bool,
}

#[allow(dead_code)]
pub fn recursos_del_paso_pendientes_de_sabotaje_y_fuga(paso: &mut PasoDeIncursion) {
    let _ = (paso.trampa, paso.posicion_de_nave, paso.velocidad_de_avance);
    paso.disparos.vaciar();
    paso.recolectables.soltar(glam::Vec3::ZERO, 0);
}

#[allow(dead_code)]
pub fn roce_de_ejemplo_pendiente_de_sabotaje(alejamiento: Vec2) -> ChoqueInterior {
    ChoqueInterior {
        alejamiento,
        es_roce: true,
    }
}
