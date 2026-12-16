use glam::{Mat4, Quat, Vec2, Vec3};

use super::arena::Traslado;
use super::persecucion::FONDO_VISIBLE;
use super::sucesos::Suceso;
use crate::motor::Resplandor;
use crate::utilidades::Azar;

const PRIMER_BIDON: f32 = 8.0;
const ESPERA_ENTRE_BIDONES: f32 = 11.0;
const PROFUNDIDAD_DE_ENTRADA: f32 = -420.0;
const PROFUNDIDAD_EN_CAMPO_ABIERTO: f32 = -220.0;
const ALCANCE_EN_CAMPO_ABIERTO: f32 = 320.0;
const ZONA_DE_BIDONES: Vec2 = Vec2::new(26.0, 14.0);
const SEMILLAS_POR_HILERA: usize = 4;
const PASO_DE_LA_HILERA: f32 = 16.0;
const LADEO_DE_LA_HILERA: f32 = 3.0;
const SEMILLAS_POR_SILO: usize = 4;
const DISPERSION_DE_SEMILLAS: f32 = 3.5;
const RADIO_DE_RECOGIDA: f32 = 3.0;
const DISTANCIA_DE_ATRACCION: f32 = 11.0;
const VELOCIDAD_DE_ATRACCION: f32 = 26.0;
const TAMANIO_DEL_BIDON: f32 = 3.4;
const HUECO_DEL_BRILLO_DEL_BIDON: f32 = 1.5;
const RADIO_DEL_BRILLO_DEL_BIDON: f32 = 4.8;
const COLOR_DEL_BRILLO_DEL_BIDON: [f32; 4] = [0.06, 0.62, 0.56, 0.0];
const TAMANIO_DE_LA_SEMILLA: f32 = 2.6;
const ENDEREZADO_DE_LA_SEMILLA: f32 = 0.37;
const HUECO_DEL_BRILLO_DE_SEMILLA: f32 = 2.0;
const RADIO_DEL_BRILLO_DE_SEMILLA: f32 = 2.6;
const COLOR_DEL_BRILLO_DE_SEMILLA: [f32; 4] = [0.6, 0.32, 0.02, 0.0];
const RITMO_DE_GIRO: f32 = 2.2;
const SEMILLA_DEL_AZAR: u32 = 6161;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Clase {
    Bidon,
    Semilla,
}

struct Recolectable {
    clase: Clase,
    posicion: Vec3,
    giro: f32,
}

pub struct Recolectables {
    lista: Vec<Recolectable>,
    azar: Azar,
    espera_de_bidon: f32,
    en_campo_abierto: bool,
}

impl Recolectables {
    pub fn nuevos() -> Self {
        Self {
            lista: Vec::new(),
            azar: Azar::nuevo(SEMILLA_DEL_AZAR),
            espera_de_bidon: PRIMER_BIDON,
            en_campo_abierto: false,
        }
    }

    pub fn abrir_el_campo(&mut self, abierto: bool) {
        self.en_campo_abierto = abierto;
    }

    pub fn trasladar(&mut self, traslado: &Traslado) {
        for recolectable in &mut self.lista {
            recolectable.posicion = traslado.fijo(recolectable.posicion);
        }
    }

    pub fn soltar_semillas(&mut self, lugar: Vec3) {
        self.soltar(lugar, SEMILLAS_POR_SILO);
    }

    pub fn soltar(&mut self, lugar: Vec3, cantidad: usize) {
        for _ in 0..cantidad {
            let desvio = Vec3::new(
                self.azar
                    .entre(-DISPERSION_DE_SEMILLAS, DISPERSION_DE_SEMILLAS),
                self.azar
                    .entre(-DISPERSION_DE_SEMILLAS, DISPERSION_DE_SEMILLAS),
                self.azar
                    .entre(-DISPERSION_DE_SEMILLAS, DISPERSION_DE_SEMILLAS),
            );
            self.agregar(Clase::Semilla, lugar + desvio);
        }
    }

    pub fn actualizar(&mut self, velocidad_de_avance: f32, objetivo: Vec2, delta: f32) {
        self.espera_de_bidon -= delta;
        if self.espera_de_bidon <= 0.0 {
            self.espera_de_bidon = ESPERA_ENTRE_BIDONES;
            let profundidad = if self.en_campo_abierto {
                PROFUNDIDAD_EN_CAMPO_ABIERTO
            } else {
                PROFUNDIDAD_DE_ENTRADA
            };
            let lugar = Vec3::new(
                self.azar.entre(-ZONA_DE_BIDONES.x, ZONA_DE_BIDONES.x),
                self.azar.entre(-ZONA_DE_BIDONES.y, ZONA_DE_BIDONES.y),
                profundidad,
            );
            self.agregar(Clase::Bidon, lugar);
        }
        let blanco = objetivo.extend(0.0);
        for recolectable in &mut self.lista {
            recolectable.posicion.z += velocidad_de_avance * delta;
            recolectable.giro += RITMO_DE_GIRO * delta;
            let hacia_la_nave = blanco - recolectable.posicion;
            if hacia_la_nave.length() < DISTANCIA_DE_ATRACCION {
                let tiron = hacia_la_nave.normalize_or_zero() * VELOCIDAD_DE_ATRACCION * delta;
                recolectable.posicion += tiron;
            }
        }
        let abierto = self.en_campo_abierto;
        self.lista.retain(|recolectable| {
            if abierto {
                recolectable.posicion.length() <= ALCANCE_EN_CAMPO_ABIERTO
            } else {
                recolectable.posicion.z <= FONDO_VISIBLE
            }
        });
    }

    pub fn recoger(&mut self, lugar: Vec3, sucesos: &mut Vec<Suceso>) {
        self.lista.retain(|recolectable| {
            let esta_al_alcance = recolectable.posicion.distance(lugar) <= RADIO_DE_RECOGIDA;
            if esta_al_alcance {
                sucesos.push(match recolectable.clase {
                    Clase::Bidon => Suceso::BidonRecogido,
                    Clase::Semilla => Suceso::SemillaRecogida,
                });
            }
            !esta_al_alcance
        });
    }

    pub fn bidones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.de_clase(Clase::Bidon).map(|bidon| {
            let rotacion = Quat::from_rotation_y(bidon.giro) * Quat::from_rotation_z(0.3);
            Mat4::from_scale_rotation_translation(
                Vec3::splat(TAMANIO_DEL_BIDON),
                rotacion,
                bidon.posicion,
            )
        })
    }

    pub fn brillos(&self) -> impl Iterator<Item = Resplandor> + '_ {
        self.lista
            .iter()
            .map(|recolectable| match recolectable.clase {
                Clase::Bidon => Resplandor::redondo(
                    recolectable.posicion - Vec3::Z * HUECO_DEL_BRILLO_DEL_BIDON,
                    RADIO_DEL_BRILLO_DEL_BIDON,
                    COLOR_DEL_BRILLO_DEL_BIDON,
                ),
                Clase::Semilla => Resplandor::redondo(
                    recolectable.posicion - Vec3::Z * HUECO_DEL_BRILLO_DE_SEMILLA,
                    RADIO_DEL_BRILLO_DE_SEMILLA,
                    COLOR_DEL_BRILLO_DE_SEMILLA,
                ),
            })
    }

    pub fn semillas(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.de_clase(Clase::Semilla).map(|semilla| {
            let rotacion = Quat::from_rotation_y(semilla.giro * 2.0)
                * Quat::from_rotation_z(ENDEREZADO_DE_LA_SEMILLA);
            Mat4::from_scale_rotation_translation(
                Vec3::splat(TAMANIO_DE_LA_SEMILLA),
                rotacion,
                semilla.posicion,
            )
        })
    }

    pub fn tender_una_hilera(&mut self, altura: f32) {
        let columna = self.azar.entre(-ZONA_DE_BIDONES.x, ZONA_DE_BIDONES.x);
        let ladeo = self.azar.entre(-LADEO_DE_LA_HILERA, LADEO_DE_LA_HILERA);
        for puesto in 0..SEMILLAS_POR_HILERA {
            let paso = puesto as f32;
            let lugar = Vec3::new(
                columna + ladeo * paso,
                altura,
                PROFUNDIDAD_DE_ENTRADA - PASO_DE_LA_HILERA * paso,
            );
            self.agregar(Clase::Semilla, lugar);
        }
    }

    pub fn soltar_bidon(&mut self, lugar: Vec3) {
        self.agregar(Clase::Bidon, lugar);
    }

    fn agregar(&mut self, clase: Clase, posicion: Vec3) {
        self.lista.push(Recolectable {
            clase,
            posicion,
            giro: 0.0,
        });
    }

    fn de_clase(&self, clase: Clase) -> impl Iterator<Item = &Recolectable> + '_ {
        self.lista
            .iter()
            .filter(move |recolectable| recolectable.clase == clase)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{PRIMER_BIDON, Recolectables, SEMILLAS_POR_SILO};
    use crate::juego::sucesos::Suceso;
    use glam::{Vec2, Vec3};

    const CUADRO: f32 = 1.0 / 60.0;

    #[test]
    fn un_silo_roto_suelta_semillas_que_se_recogen_al_pasar() {
        let mut recolectables = Recolectables::nuevos();
        recolectables.soltar_semillas(Vec3::new(0.0, 0.0, -40.0));
        assert_eq!(recolectables.semillas().count(), SEMILLAS_POR_SILO);
        let mut sucesos = Vec::new();
        for _ in 0..90 {
            recolectables.actualizar(70.0, Vec2::ZERO, CUADRO);
            recolectables.recoger(Vec3::ZERO, &mut sucesos);
        }
        assert_eq!(sucesos, vec![Suceso::SemillaRecogida; SEMILLAS_POR_SILO]);
        assert_eq!(recolectables.semillas().count(), 0);
    }

    #[test]
    fn los_bidones_llegan_cada_cierto_tiempo_y_se_pierden_si_no_se_recogen() {
        let mut recolectables = Recolectables::nuevos();
        let lejos = Vec2::new(900.0, 900.0);
        for _ in 0..((PRIMER_BIDON + 0.5) * 60.0) as u32 {
            recolectables.actualizar(70.0, lejos, CUADRO);
        }
        assert_eq!(recolectables.bidones().count(), 1);
        for _ in 0..(8.0 * 60.0) as u32 {
            recolectables.actualizar(70.0, lejos, CUADRO);
        }
        assert_eq!(recolectables.bidones().count(), 0);
    }
}
