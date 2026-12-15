use glam::{Mat4, Vec3};

use super::casco::{
    COMPUERTAS, EJE_DEL_TAMBOR, EJES, ENCAJE_DEL_TAMBOR, OJOS, TAMANIO, forma_para_la_nave,
};
use super::conducta::{AVISO_DEL_HAZ, Fase, Nodriza};
use crate::juego::arena::marco::Marco;
use crate::juego::cosechadora::BOCA_DEL_MODELO;
use crate::motor::Resplandor;

const ROJO: [f32; 4] = [1.6, 0.1, 0.05, 0.75];
const AMBAR: [f32; 4] = [1.3, 0.55, 0.08, 0.5];
const BRASA: [f32; 4] = [1.7, 0.62, 0.12, 0.6];
const HOJA: [f32; 4] = [0.45, 0.85, 0.3, 0.5];
const SEMILLA: [f32; 4] = [1.2, 0.85, 0.2, 0.6];
const CENTRO_CLARO: [f32; 3] = [1.0, 0.85, 0.65];
const PUNTOS_DEL_HAZ: usize = 14;
const PASO_DEL_HAZ: f32 = 22.0;
const PIEZAS_SUCCIONADAS: usize = 26;
const VIDA_DE_LA_PIEZA: f32 = 1.8;
const ANCHO_DE_LA_SUCCION: Vec3 = Vec3::new(0.3, 0.22, 0.0);
const LARGO_DE_LA_SUCCION: f32 = 0.55;
const PARTE_MINIMA: f32 = 0.4;

#[derive(Clone, Copy)]
pub struct FormasDeLaNodriza {
    pub casco: Mat4,
    pub tambor: Mat4,
}

impl Nodriza {
    pub fn formas(&self, marco: &Marco) -> FormasDeLaNodriza {
        let casco = forma_para_la_nave(marco, self.trago.as_ref());
        FormasDeLaNodriza {
            casco,
            tambor: casco
                * Mat4::from_translation(EJE_DEL_TAMBOR)
                * Mat4::from_rotation_x(self.giro_del_tambor)
                * Mat4::from_scale(Vec3::splat(ENCAJE_DEL_TAMBOR)),
        }
    }

    pub fn brillos(&self, marco: &Marco, densidad: f32) -> Vec<Resplandor> {
        let forma = self.formas(marco).casco;
        let en = |local: Vec3| forma.transform_point3(local);
        let mut brillos = Vec::new();
        for (ojo, lugar) in OJOS.iter().enumerate() {
            if self.vida_de_ojos[ojo] > 0 {
                let carga = self.carga_del_ojo(ojo);
                brillos.push(
                    Resplandor::redondo(en(*lugar), 11.0 * (1.0 + carga), ROJO)
                        .con_nucleo(CENTRO_CLARO, 0.3),
                );
            }
        }
        self.trazar_el_haz(&forma, &mut brillos);
        let parpadeo = 0.6 + 0.4 * (self.tiempo * 5.0).sin();
        if self.fase == Fase::Defensas {
            for (compuerta, lugar) in COMPUERTAS.iter().enumerate() {
                if self.vida_de_compuertas[compuerta] > 0 {
                    brillos.push(Resplandor::redondo(en(*lugar), 13.0, AMBAR).atenuado(parpadeo));
                }
            }
        }
        if self.fase == Fase::Tambor {
            let fuerza = if self.freno > 0.0 { 1.0 } else { parpadeo };
            for (eje, lugar) in EJES.iter().enumerate() {
                if self.vida_de_ejes[eje] > 0 {
                    brillos.push(
                        Resplandor::redondo(en(*lugar), 12.0, BRASA)
                            .con_nucleo(CENTRO_CLARO, 0.3)
                            .atenuado(fuerza),
                    );
                }
            }
        }
        if self.fase != Fase::Defensas {
            let latido = 0.7 + 0.3 * (self.tiempo * 9.0).sin();
            brillos.push(
                Resplandor::redondo(en(BOCA_DEL_MODELO), 0.09 * TAMANIO, BRASA)
                    .con_nucleo(CENTRO_CLARO, 0.35)
                    .atenuado(latido),
            );
            self.succionar(&forma, densidad, &mut brillos);
        }
        brillos
    }

    fn carga_del_ojo(&self, ojo: usize) -> f32 {
        self.mira
            .filter(|mira| mira.ojo == ojo)
            .map_or(0.0, |mira| (mira.tiempo / AVISO_DEL_HAZ).min(1.0))
    }

    fn trazar_el_haz(&self, forma: &Mat4, brillos: &mut Vec<Resplandor>) {
        let Some(mira) = self.mira else {
            return;
        };
        let carga = (mira.tiempo / AVISO_DEL_HAZ).min(1.0);
        let origen = forma.transform_point3(OJOS[mira.ojo]);
        let rumbo = forma.transform_vector3(mira.hacia).normalize_or(Vec3::Z);
        for punto in 1..=PUNTOS_DEL_HAZ {
            let lugar = origen + rumbo * PASO_DEL_HAZ * punto as f32;
            brillos.push(
                Resplandor::redondo(lugar, 1.2 + 1.6 * carga, ROJO)
                    .alargado(rumbo * PASO_DEL_HAZ * 0.5)
                    .atenuado(0.25 + 0.6 * carga),
            );
        }
    }

    fn succionar(&self, forma: &Mat4, densidad: f32, brillos: &mut Vec<Resplandor>) {
        let cuantas = (PIEZAS_SUCCIONADAS as f32 * densidad.clamp(PARTE_MINIMA, 1.0)) as usize;
        for indice in 0..cuantas {
            let reloj = self.tiempo / VIDA_DE_LA_PIEZA + indice as f32 / cuantas as f32;
            let semilla = indice as f32 * 5.17 + reloj.floor() * 2.71;
            let edad = reloj.fract();
            let desvio = Vec3::new(ruido(semilla) - 0.5, ruido(semilla + 1.3) - 0.5, 0.0)
                * 2.0
                * ANCHO_DE_LA_SUCCION;
            let lejos = BOCA_DEL_MODELO + desvio + Vec3::Z * LARGO_DE_LA_SUCCION;
            let local = lejos.lerp(BOCA_DEL_MODELO, edad * edad);
            let color = if indice % 3 == 0 { SEMILLA } else { HOJA };
            brillos.push(
                Resplandor::redondo(forma.transform_point3(local), 2.2, color)
                    .atenuado((edad * 5.0).min(1.0)),
            );
        }
    }
}

fn ruido(semilla: f32) -> f32 {
    ((semilla * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}
