use glam::{Mat4, Quat, Vec3};

use super::trampa::Trampa;
use crate::utilidades::{Azar, avance_entre};

pub const BOMBAS_MAXIMAS: u32 = 3;

const VELOCIDAD_DE_VUELO: f32 = 95.0;
const TIEMPO_DE_VUELO: f32 = 0.65;
const TAMANIO_EN_VUELO: f32 = 1.1;
const GIRO_EN_VUELO: f32 = 9.0;
const RADIO_DE_LA_ZARZA: f32 = 24.0;
const DURACION_DE_LA_ZARZA: f32 = 4.5;
const TIEMPO_DE_BROTE: f32 = 0.45;
const TIEMPO_DE_MARCHITAR: f32 = 0.7;
const TALLOS: usize = 44;
const GROSOR_DEL_TALLO: f32 = 0.45;
const MECIDO_DEL_TALLO: f32 = 0.12;
const SEMILLA_DE_LOS_TALLOS: u32 = 3131;

struct Vuelo {
    posicion: Vec3,
    rumbo: Vec3,
    tiempo: f32,
}

struct Zarza {
    centro: Vec3,
    tiempo: f32,
}

pub struct BombasSemilla {
    disponibles: u32,
    vuelo: Option<Vuelo>,
    zarza: Option<Zarza>,
}

impl Default for BombasSemilla {
    fn default() -> Self {
        Self {
            disponibles: BOMBAS_MAXIMAS,
            vuelo: None,
            zarza: None,
        }
    }
}

impl BombasSemilla {
    pub fn lanzar(&mut self, origen: Vec3, rumbo: Vec3) -> bool {
        let puede = self.disponibles > 0 && self.vuelo.is_none();
        if puede {
            self.disponibles -= 1;
            self.vuelo = Some(Vuelo {
                posicion: origen,
                rumbo: rumbo.normalize_or(Vec3::NEG_Z),
                tiempo: 0.0,
            });
        }
        puede
    }

    pub fn actualizar(&mut self, delta: f32) -> bool {
        if let Some(zarza) = &mut self.zarza {
            zarza.tiempo += delta;
            if zarza.tiempo >= DURACION_DE_LA_ZARZA {
                self.zarza = None;
            }
        }
        let Some(vuelo) = &mut self.vuelo else {
            return false;
        };
        vuelo.tiempo += delta;
        vuelo.posicion += vuelo.rumbo * VELOCIDAD_DE_VUELO * delta;
        let florece = vuelo.tiempo >= TIEMPO_DE_VUELO;
        if florece {
            self.zarza = Some(Zarza {
                centro: vuelo.posicion,
                tiempo: 0.0,
            });
            self.vuelo = None;
        }
        florece
    }

    pub fn reponer(&mut self, cantidad: u32) {
        self.disponibles = (self.disponibles + cantidad).min(BOMBAS_MAXIMAS);
    }

    pub fn asegurar(&mut self, minimo: u32) {
        self.disponibles = self.disponibles.max(minimo.min(BOMBAS_MAXIMAS));
    }

    pub fn llenado(&self) -> f32 {
        self.disponibles as f32 / BOMBAS_MAXIMAS as f32
    }

    pub fn trampa(&self) -> Option<Trampa> {
        self.zarza.as_ref().map(|zarza| Trampa {
            centro: zarza.centro,
            radio: RADIO_DE_LA_ZARZA * zarza.crecimiento(),
        })
    }

    pub fn semillas_en_vuelo(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.vuelo.iter().map(|vuelo| {
            let giro = Quat::from_rotation_z(vuelo.tiempo * GIRO_EN_VUELO)
                * Quat::from_rotation_x(vuelo.tiempo * GIRO_EN_VUELO);
            Mat4::from_scale_rotation_translation(
                Vec3::splat(TAMANIO_EN_VUELO),
                giro,
                vuelo.posicion,
            )
        })
    }

    pub fn enredaderas(&self) -> Vec<Mat4> {
        let Some(zarza) = &self.zarza else {
            return Vec::new();
        };
        let mut azar = Azar::nuevo(SEMILLA_DE_LOS_TALLOS);
        let crecimiento = zarza.crecimiento();
        (0..TALLOS)
            .map(|_| {
                let rumbo = Vec3::new(
                    azar.entre(-1.0, 1.0),
                    azar.entre(-1.0, 1.0),
                    azar.entre(-0.6, 0.6),
                );
                let mecido = (zarza.tiempo * 2.0 + azar.entre(0.0, 6.0)).sin() * MECIDO_DEL_TALLO;
                let rumbo = (rumbo + Vec3::Y * mecido).normalize_or(Vec3::Y);
                let largo = RADIO_DE_LA_ZARZA * crecimiento * azar.entre(0.45, 1.0);
                Mat4::from_scale_rotation_translation(
                    Vec3::new(GROSOR_DEL_TALLO, GROSOR_DEL_TALLO, largo.max(0.01)),
                    Quat::from_rotation_arc(Vec3::Z, rumbo),
                    zarza.centro + rumbo * largo * 0.5,
                )
            })
            .collect()
    }
}

impl Zarza {
    fn crecimiento(&self) -> f32 {
        let brote = avance_entre(self.tiempo, 0.0, TIEMPO_DE_BROTE);
        let marchitar = avance_entre(
            self.tiempo,
            DURACION_DE_LA_ZARZA - TIEMPO_DE_MARCHITAR,
            DURACION_DE_LA_ZARZA,
        );
        brote * (1.0 - marchitar)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{BOMBAS_MAXIMAS, BombasSemilla, DURACION_DE_LA_ZARZA, TALLOS};
    use glam::Vec3;

    const CUADRO: f32 = 1.0 / 60.0;

    fn esperar_a_que_florezca(bombas: &mut BombasSemilla) {
        for _ in 0..600 {
            if bombas.actualizar(CUADRO) {
                return;
            }
        }
        panic!("la bomba nunca florecio");
    }

    #[test]
    fn la_bomba_vuela_florece_delante_y_se_marchita() {
        let mut bombas = BombasSemilla::default();
        assert!(bombas.lanzar(Vec3::ZERO, Vec3::NEG_Z));
        assert!(!bombas.lanzar(Vec3::ZERO, Vec3::NEG_Z));
        assert!(bombas.trampa().is_none());
        esperar_a_que_florezca(&mut bombas);
        bombas.actualizar(1.0);
        let trampa = bombas
            .trampa()
            .map(|trampa| (trampa.centro.z < -40.0, trampa.radio > 20.0));
        assert_eq!(trampa, Some((true, true)));
        assert_eq!(bombas.enredaderas().len(), TALLOS);
        bombas.actualizar(DURACION_DE_LA_ZARZA);
        assert!(bombas.trampa().is_none());
        assert!(bombas.enredaderas().is_empty());
    }

    #[test]
    fn la_semilla_vuela_hacia_donde_apunta_el_morro() {
        let mut bombas = BombasSemilla::default();
        let rumbo = Vec3::new(0.3, 0.25, -1.0).normalize();
        assert!(bombas.lanzar(Vec3::ZERO, rumbo));
        esperar_a_que_florezca(&mut bombas);
        let centro = bombas.trampa().map_or(Vec3::ZERO, |trampa| trampa.centro);
        assert!(centro.normalize().abs_diff_eq(rumbo, 1e-4));
        assert!(centro.length() > 55.0);
    }

    #[test]
    fn las_bombas_se_acaban_y_se_reponen_hasta_el_maximo() {
        let mut bombas = BombasSemilla::default();
        for _ in 0..BOMBAS_MAXIMAS {
            assert!(bombas.lanzar(Vec3::ZERO, Vec3::NEG_Z));
            esperar_a_que_florezca(&mut bombas);
        }
        assert!(!bombas.lanzar(Vec3::ZERO, Vec3::NEG_Z));
        assert_eq!(bombas.llenado(), 0.0);
        bombas.reponer(BOMBAS_MAXIMAS + 5);
        assert_eq!(bombas.llenado(), 1.0);
    }
}
