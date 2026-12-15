use glam::Vec3;

use super::casco::{COMPUERTAS, EJES, FRENTE_DEL_TAMBOR, OJOS, al_mundo};
use super::conducta::{
    AVISO_DEL_HAZ, DESCANSO_DEL_FRENO, DESCANSO_DEL_OJO, ESPERA_DEL_TAMBOR, Mira, Nodriza,
};
use crate::juego::arena::cazadores::Cazadores;
use crate::juego::arena::presa::Presa;
use crate::juego::sucesos::Suceso;
use crate::utilidades::Azar;

const TIROS_DEL_HAZ: u32 = 3;
const ENTRE_TIROS_DEL_HAZ: f32 = 0.11;
const RAPIDEZ_DEL_HAZ: f32 = 150.0;
const ESPERA_DE_LAS_COMPUERTAS: f32 = 12.0;
const SEGADORES_POR_SUELTA: usize = 2;
const TOPE_DE_SEGADORES: usize = 3;
const TIROS_DEL_TAMBOR: usize = 3;
const ABANICO_DEL_TAMBOR: f32 = 0.36;
const RAPIDEZ_DEL_TAMBOR: f32 = 95.0;
const GIRO_DEL_TAMBOR: f32 = 6.0;
const DURACION_DEL_FRENO: f32 = 4.0;

impl Nodriza {
    pub(super) fn mirar_con_los_ojos(
        &mut self,
        presa: &mut Presa,
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        if let Some(mira) = &mut self.mira {
            mira.tiempo += delta;
            let toca = AVISO_DEL_HAZ + mira.lanzados as f32 * ENTRE_TIROS_DEL_HAZ;
            if self.vida_de_ojos[mira.ojo] == 0 || mira.lanzados >= TIROS_DEL_HAZ {
                self.mira = None;
                self.espera_del_ojo = DESCANSO_DEL_OJO;
            } else if mira.tiempo >= toca {
                mira.lanzados += 1;
                presa.tirar_hacia(al_mundo(OJOS[mira.ojo]), mira.hacia, RAPIDEZ_DEL_HAZ);
            }
            return;
        }
        self.espera_del_ojo -= delta;
        let vivos: Vec<usize> = (0..OJOS.len())
            .filter(|ojo| self.vida_de_ojos[*ojo] > 0)
            .collect();
        if self.espera_del_ojo > 0.0 || presa.hay_tregua || vivos.is_empty() {
            return;
        }
        self.proximo_ojo += 1;
        let ojo = vivos[self.proximo_ojo % vivos.len()];
        let origen = al_mundo(OJOS[ojo]);
        self.mira = Some(Mira {
            ojo,
            hacia: (presa.encuentro_desde(origen, RAPIDEZ_DEL_HAZ) - origen).normalize_or(Vec3::Z),
            tiempo: 0.0,
            lanzados: 0,
        });
        sucesos.push(Suceso::OjoApunta);
    }

    pub(super) fn soltar_segadores(
        &mut self,
        presa: &Presa,
        cazadores: &mut Cazadores,
        azar: &mut Azar,
        delta: f32,
    ) {
        self.espera_de_compuertas -= delta;
        let abiertas: Vec<usize> = (0..COMPUERTAS.len())
            .filter(|compuerta| self.vida_de_compuertas[*compuerta] > 0)
            .collect();
        let sobran = cazadores.cuantos() >= TOPE_DE_SEGADORES;
        if self.espera_de_compuertas > 0.0 || presa.hay_tregua || abiertas.is_empty() || sobran {
            return;
        }
        self.espera_de_compuertas = ESPERA_DE_LAS_COMPUERTAS;
        self.proxima_compuerta += 1;
        let compuerta = abiertas[self.proxima_compuerta % abiertas.len()];
        let salida = al_mundo(COMPUERTAS[compuerta]) + Vec3::Z * 20.0;
        cazadores.soltar_escuadra(salida, presa.lugar, SEGADORES_POR_SUELTA, azar);
    }

    pub(super) fn girar_el_tambor(
        &mut self,
        presa: &mut Presa,
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        let estaba_frenado = self.freno > 0.0;
        self.freno -= delta;
        let frente = al_mundo(FRENTE_DEL_TAMBOR);
        let enredado = [FRENTE_DEL_TAMBOR, EJES[0], EJES[1]]
            .into_iter()
            .any(|punto| presa.esta_atrapado(al_mundo(punto)));
        if self.freno <= -DESCANSO_DEL_FRENO && enredado {
            self.freno = DURACION_DEL_FRENO;
            sucesos.push(Suceso::TamborFrenado);
        }
        if self.freno > 0.0 {
            return;
        }
        if estaba_frenado {
            self.espera_del_tambor = ESPERA_DEL_TAMBOR;
        }
        self.giro_del_tambor += GIRO_DEL_TAMBOR * delta;
        self.espera_del_tambor -= delta;
        if self.espera_del_tambor <= 0.0 && !presa.hay_tregua {
            self.espera_del_tambor = ESPERA_DEL_TAMBOR;
            presa.tirar_en_abanico(
                frente,
                TIROS_DEL_TAMBOR,
                ABANICO_DEL_TAMBOR,
                RAPIDEZ_DEL_TAMBOR,
            );
        }
    }
}
