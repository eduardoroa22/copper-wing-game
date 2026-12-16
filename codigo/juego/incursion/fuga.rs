use glam::{Mat4, Vec2, Vec3};

use super::contrato::{ChoqueInterior, DURACION_DE_LA_FUGA, FRENADA_DE_ACTO, PasoDeIncursion};
use super::torrente::Torrente;
use crate::juego::sucesos::Suceso;
use crate::utilidades::avance_entre;

pub const ANTICIPO_DE_LAS_VIGAS: f32 = 1.6;
pub const PROFUNDIDAD_DE_APARICION: f32 = -240.0;
pub const REDUCCION_DEL_CHOQUE: f32 = 0.68;
pub const GROSOR_DE_LA_VIGA: f32 = 3.0;
const REDUCCION_DEL_GROSOR: f32 = 0.65;
const DESPEDIDA_DE_LAS_VIGAS: f32 = 30.0;
const SEMILLAS_POR_RACIMO: usize = 3;
const APERTURA_INICIAL: f32 = 0.12;
const GROSOR_DEL_FILO: f32 = 0.6;

#[derive(Clone, Copy)]
pub struct PlanDeViga {
    pub paso: f32,
    pub centro: Vec2,
    pub medio: Vec2,
}

const fn viga(paso: f32, centro: Vec2, medio: Vec2) -> PlanDeViga {
    PlanDeViga {
        paso,
        centro,
        medio,
    }
}

pub const PLAN_DE_VIGAS: [PlanDeViga; 5] = [
    viga(5.2, Vec2::new(-8.0, 1.5), Vec2::new(17.0, 2.4)),
    viga(7.0, Vec2::new(4.0, -4.0), Vec2::new(2.6, 12.0)),
    viga(8.8, Vec2::new(-7.0, -5.0), Vec2::new(6.5, 5.5)),
    viga(10.6, Vec2::new(9.0, -2.0), Vec2::new(16.0, 2.4)),
    viga(12.4, Vec2::new(2.0, 6.0), Vec2::new(7.0, 5.0)),
];

const RACIMOS: [(f32, Vec2); 7] = [
    (3.1, Vec2::new(0.0, -6.0)),
    (4.6, Vec2::new(12.0, 4.0)),
    (6.4, Vec2::new(-11.0, 7.0)),
    (8.2, Vec2::new(11.0, 8.0)),
    (10.0, Vec2::new(-12.0, -8.0)),
    (11.8, Vec2::new(-7.0, -7.0)),
    (12.9, Vec2::new(0.0, -1.0)),
];

pub struct Viga {
    pub plan: PlanDeViga,
    pub profundidad: f32,
    profundidad_anterior: f32,
    ya_golpeo: bool,
}

impl Viga {
    pub fn forma(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            (self.plan.medio * 2.0).extend(GROSOR_DE_LA_VIGA),
            Default::default(),
            self.plan.centro.extend(self.profundidad),
        )
    }

    pub fn filos(&self) -> [Mat4; 2] {
        let medio = self.plan.medio;
        let frente = self.profundidad + GROSOR_DE_LA_VIGA * 0.5;
        let (desvio, tamanio) = if medio.x >= medio.y {
            (
                Vec2::new(0.0, medio.y),
                Vec2::new(medio.x * 2.0, GROSOR_DEL_FILO),
            )
        } else {
            (
                Vec2::new(medio.x, 0.0),
                Vec2::new(GROSOR_DEL_FILO, medio.y * 2.0),
            )
        };
        [-1.0, 1.0].map(|lado| {
            Mat4::from_scale_rotation_translation(
                tamanio.extend(GROSOR_DEL_FILO),
                Default::default(),
                (self.plan.centro + desvio * lado).extend(frente),
            )
        })
    }

    fn choca_con(&self, lugar: Vec3, radio: f32) -> Option<Vec2> {
        let fondo =
            GROSOR_DE_LA_VIGA * 0.5 * REDUCCION_DEL_CHOQUE.min(REDUCCION_DEL_GROSOR) + radio;
        let cerca = self.profundidad.min(self.profundidad_anterior) - fondo;
        let lejos = self.profundidad.max(self.profundidad_anterior) + fondo;
        if self.ya_golpeo || lugar.z < cerca || lugar.z > lejos {
            return None;
        }
        let medio = self.plan.medio * REDUCCION_DEL_CHOQUE;
        let posicion = lugar.truncate();
        let desde_el_centro = posicion - self.plan.centro;
        let punto = self.plan.centro + desde_el_centro.clamp(-medio, medio);
        let separacion = posicion - punto;
        (separacion.length() <= radio).then(|| {
            if separacion.length_squared() > 1e-6 {
                separacion
            } else {
                desde_el_centro
            }
        })
    }
}

#[derive(Default)]
pub struct FugaInterior {
    tiempo: f32,
    esta_activa: bool,
    densidad: Option<f32>,
    pub(super) torrente: Torrente,
    pub(super) vigas: Vec<Viga>,
    vigas_lanzadas: usize,
    racimos_soltados: usize,
}

impl FugaInterior {
    pub fn activar(&mut self) {
        self.tiempo = 0.0;
        self.esta_activa = true;
        self.torrente.vaciar();
        self.vigas.clear();
        self.vigas_lanzadas = 0;
        self.racimos_soltados = 0;
    }

    pub fn ajustar_densidad(&mut self, densidad: f32) {
        self.densidad = Some(densidad.clamp(0.0, 1.0));
    }

    pub fn actualizar(&mut self, paso: &mut PasoDeIncursion) {
        if !self.esta_activa || self.termino() {
            return;
        }
        self.tiempo += paso.delta;
        let caudal = avance_entre(self.tiempo, 0.0, FRENADA_DE_ACTO);
        let densidad = self.densidad.unwrap_or(1.0);
        self.torrente.actualizar(caudal, densidad, paso.delta);
        self.lanzar_vigas(paso);
        self.soltar_semillas(paso);
        for viga in &mut self.vigas {
            viga.profundidad_anterior = viga.profundidad;
            viga.profundidad += paso.velocidad_de_avance * paso.delta;
        }
        self.vigas
            .retain(|viga| viga.profundidad < DESPEDIDA_DE_LAS_VIGAS);
        if self.termino() {
            paso.sucesos.push(Suceso::SalidaAlCielo);
        }
    }

    pub fn evaluar_choque(&mut self, lugar: Vec3, radio: f32) -> Option<ChoqueInterior> {
        let viga = self
            .vigas
            .iter_mut()
            .find(|viga| viga.choca_con(lugar, radio).is_some())?;
        let alejamiento = viga.choca_con(lugar, radio)?;
        viga.ya_golpeo = true;
        Some(ChoqueInterior {
            alejamiento,
            es_roce: false,
        })
    }

    pub fn apertura_de_salida(&self) -> f32 {
        if !self.esta_activa {
            return 0.0;
        }
        let avance = avance_entre(self.tiempo, 0.0, DURACION_DE_LA_FUGA);
        let suave = avance * avance * (3.0 - 2.0 * avance);
        APERTURA_INICIAL + (1.0 - APERTURA_INICIAL) * suave
    }

    pub fn tiempo(&self) -> f32 {
        self.tiempo
    }

    pub fn termino(&self) -> bool {
        self.esta_activa && self.tiempo >= DURACION_DE_LA_FUGA
    }

    pub fn aviso_de_viga(&self, viga: &Viga) -> f32 {
        let restante = viga.plan.paso - self.tiempo;
        (1.0 - restante / ANTICIPO_DE_LAS_VIGAS).clamp(0.0, 1.0)
    }

    fn lanzar_vigas(&mut self, paso: &mut PasoDeIncursion) {
        while let Some(plan) = PLAN_DE_VIGAS.get(self.vigas_lanzadas) {
            if self.tiempo < plan.paso - ANTICIPO_DE_LAS_VIGAS {
                break;
            }
            self.vigas.push(Viga {
                plan: *plan,
                profundidad: PROFUNDIDAD_DE_APARICION,
                profundidad_anterior: PROFUNDIDAD_DE_APARICION,
                ya_golpeo: false,
            });
            self.vigas_lanzadas += 1;
            paso.sucesos.push(Suceso::ChatarraAvisa);
        }
    }

    fn soltar_semillas(&mut self, paso: &mut PasoDeIncursion) {
        while let Some((momento, lugar)) = RACIMOS.get(self.racimos_soltados) {
            if self.tiempo < *momento {
                break;
            }
            paso.recolectables
                .soltar(lugar.extend(PROFUNDIDAD_DE_APARICION), SEMILLAS_POR_RACIMO);
            self.racimos_soltados += 1;
        }
    }
}
