use std::f32::consts::TAU;

use glam::{Mat4, Vec2, Vec3};

use super::pilotaje::RADIO_DEL_CERCO;
use crate::juego::escenario::{forma_de_la_terraza, salida_de_la_terraza};
use crate::juego::piezas::{Pieza, Piezas};
use crate::juego::proyectiles::Impacto;
use crate::juego::silo::{Papel, Silo};
use crate::utilidades::Azar;

const ISLAS: usize = 16;
const ALTURA_DEL_PASTO: (f32, f32) = (-36.0, -28.0);
const ANCHO_DE_LAS_ISLAS: (f32, f32) = (34.0, 62.0);
const MONTES: usize = 8;
const LEJANIA_DE_LOS_MONTES: f32 = RADIO_DEL_CERCO + 130.0;
const ALTURA_DE_LOS_MONTES: (f32, f32) = (-10.0, 46.0);
const ANCHO_DE_LOS_MONTES: (f32, f32) = (80.0, 130.0);
const SILOS: usize = 9;
const ALTURA_DE_LOS_SILOS: (f32, f32) = (-4.0, 34.0);
const TAMANIO_DE_LOS_SILOS: (f32, f32) = (15.0, 22.0);
const PASILLO_DE_ENTRADA: f32 = 34.0;
const MARGEN_DEL_PASO: f32 = 45.0;
const ALTURA_DEL_PASO: f32 = -50.0;
const RAPIDEZ_DE_DESCENSO: f32 = 34.0;
const GIRO_AUREO: f32 = 2.399_963;

struct Isla {
    suelo: Vec3,
    ancho: f32,
    estiramiento: f32,
    giro: f32,
}

impl Isla {
    fn forma(&self) -> Mat4 {
        forma_de_la_terraza(self.suelo, self.ancho, self.estiramiento, self.giro)
    }
}

pub struct Terreno {
    islas: Vec<Isla>,
    silos: Vec<Silo>,
}

impl Terreno {
    pub fn sembrar(azar: &mut Azar) -> Self {
        let mut islas: Vec<Isla> = (0..ISLAS)
            .map(|indice| {
                let lugar = repartir(indice, ISLAS, RADIO_DEL_CERCO * 0.95);
                isla(azar, lugar, ALTURA_DEL_PASTO, ANCHO_DE_LAS_ISLAS)
            })
            .collect();
        islas.extend((0..MONTES).map(|indice| {
            let angulo = (indice as f32 + 0.5) / MONTES as f32 * TAU;
            let lugar = Vec2::new(angulo.sin(), angulo.cos()) * LEJANIA_DE_LOS_MONTES;
            isla(azar, lugar, ALTURA_DE_LOS_MONTES, ANCHO_DE_LOS_MONTES)
        }));
        let silos = (0..SILOS)
            .filter_map(|indice| {
                let lugar = repartir(indice + 2, SILOS + 2, RADIO_DEL_CERCO * 0.75);
                let estorba = lugar.x.abs() < PASILLO_DE_ENTRADA;
                let altura = azar.entre(ALTURA_DE_LOS_SILOS.0, ALTURA_DE_LOS_SILOS.1);
                let tamanio = azar.entre(TAMANIO_DE_LOS_SILOS.0, TAMANIO_DE_LOS_SILOS.1);
                let inclinacion = azar.entre(-0.5, 0.5);
                let centro = Vec3::new(lugar.x, altura, lugar.y);
                (!estorba)
                    .then(|| Silo::nuevo(azar, Papel::Obstaculo, centro, tamanio, inclinacion))
            })
            .collect();
        Self { islas, silos }
    }

    pub fn despejar(&mut self, estorba: impl Fn(Vec3) -> bool) {
        self.islas.retain(|isla| !estorba(isla.suelo));
        self.silos.retain(|silo| !estorba(silo.posicion));
    }

    pub fn actualizar(&mut self, delta: f32) {
        for silo in &mut self.silos {
            silo.avanzar(0.0, delta);
        }
    }

    pub fn abrir_paso(&mut self, nave: Vec3, delta: f32) {
        for isla in &mut self.islas {
            let estorba = (isla.suelo.x - nave.x).abs() < isla.ancho * 0.5 + MARGEN_DEL_PASO;
            if estorba && isla.suelo.y > ALTURA_DEL_PASO {
                isla.suelo.y = (isla.suelo.y - RAPIDEZ_DE_DESCENSO * delta).max(ALTURA_DEL_PASO);
            }
        }
    }

    #[cfg(test)]
    pub fn mas_alta_en_el_paso(&self, nave: Vec3) -> f32 {
        self.islas
            .iter()
            .filter(|isla| (isla.suelo.x - nave.x).abs() < isla.ancho * 0.5)
            .map(|isla| isla.suelo.y)
            .fold(f32::MIN, f32::max)
    }

    pub fn salida_de_la_tierra(&self, punto: Vec3, radio: f32) -> Option<Vec3> {
        self.islas
            .iter()
            .filter(|isla| (isla.suelo - punto).with_y(0.0).length() < isla.ancho + radio)
            .find_map(|isla| salida_de_la_terraza(isla.forma(), punto, radio))
    }

    #[cfg(test)]
    pub fn poner_una_isla(&mut self, suelo: Vec3, ancho: f32) {
        self.islas.push(Isla {
            suelo,
            ancho,
            estiramiento: 1.0,
            giro: 0.4,
        });
    }

    pub fn suelos_bajos(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.islas.iter().take(ISLAS).map(|isla| isla.suelo)
    }

    pub fn recibir_disparo(&mut self, punto: Vec3, radio: f32) -> Option<Impacto> {
        let indice = self.silos.iter().position(|silo| silo.toca(punto, radio))?;
        let silo = &mut self.silos[indice];
        silo.aguante = silo.aguante.saturating_sub(1);
        if silo.aguante > 0 {
            return Some(Impacto {
                lugar: punto,
                fue_destruido: false,
            });
        }
        Some(Impacto {
            lugar: self.silos.swap_remove(indice).posicion,
            fue_destruido: true,
        })
    }

    pub fn chocar_con(&mut self, punto: Vec3, radio: f32) -> Option<Vec3> {
        let silo = self
            .silos
            .iter_mut()
            .find(|silo| !silo.fue_golpeado && silo.toca(punto, radio))?;
        let alejamiento = punto - silo.punto_mas_cercano(punto);
        silo.salir_despedido(-alejamiento);
        Some(alejamiento)
    }

    pub fn agregar_piezas(&self, piezas: &mut Piezas) {
        piezas.extend(
            self.islas
                .iter()
                .map(|isla| (Pieza::TerrazaFlotante, isla.forma(), 0.0)),
        );
    }

    pub fn silos(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.silos.iter().map(Silo::transformacion)
    }
}

fn isla(azar: &mut Azar, lugar: Vec2, alturas: (f32, f32), anchos: (f32, f32)) -> Isla {
    Isla {
        suelo: Vec3::new(lugar.x, azar.entre(alturas.0, alturas.1), lugar.y),
        ancho: azar.entre(anchos.0, anchos.1),
        estiramiento: azar.entre(0.7, 1.0),
        giro: azar.entre(0.0, TAU),
    }
}

fn repartir(indice: usize, cantidad: usize, radio: f32) -> Vec2 {
    let lejania = ((indice as f32 + 0.5) / cantidad as f32).sqrt() * radio;
    Vec2::from_angle(indice as f32 * GIRO_AUREO) * lejania
}
