use glam::{Mat4, Vec2, Vec3};

use super::amenazas::Blanco;
use super::arsenal::{VELOCIDAD_DEL_LASER, linea_de_tiro};
use super::morro::mando_para_apuntar;
use super::nave::Nave;
use super::rumbo_sobre_el_agua::blancos_sobre_el_agua;
use super::simulacion::Simulacion;

const PROFUNDIDAD_MINIMA: f32 = 12.0;
const SEGADOR_DEMASIADO_CERCA: f32 = 15.0;
const ALCANCE_LATERAL_DEL_SILO: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Objetivo {
    Ninguno,
    Premio(Vec3),
    Enemigo(Vec3),
}

#[derive(Default)]
pub struct Punteria {
    activa: bool,
    desvio: Vec2,
}

pub fn lugar(transformacion: Mat4) -> Vec3 {
    transformacion.w_axis.truncate()
}

impl Punteria {
    pub fn fijar(&mut self, activa: bool, desvio: Vec2) {
        self.activa = activa;
        self.desvio = desvio;
    }

    pub fn esta_activa(&self) -> bool {
        self.activa
    }

    pub fn mando(&self, simulacion: &Simulacion, avance: f32) -> Option<Vec2> {
        if !self.activa {
            return None;
        }
        let Objetivo::Enemigo(blanco) = elegir_blanco(simulacion) else {
            return None;
        };
        let blanco = Blanco {
            centro: blanco + self.desvio.extend(0.0),
            velocidad: velocidad_de(simulacion, blanco, avance),
            radio: 0.0,
        };
        Some(mando_de_punteria(&simulacion.nave, blanco))
    }
}

fn velocidad_de(simulacion: &Simulacion, punto: Vec3, avance: f32) -> Vec3 {
    let mut blancos = simulacion.amenazas.blancos();
    blancos.extend(simulacion.rescate.blancos());
    blancos.extend(simulacion.incursion.blancos());
    blancos
        .iter()
        .find(|blanco| blanco.centro.distance(punto) < 0.5)
        .map_or(Vec3::Z * avance, |blanco| blanco.velocidad)
}

pub fn elegir_blanco(simulacion: &Simulacion) -> Objetivo {
    let amenazas = &simulacion.amenazas;
    let recolectables = &simulacion.recolectables;
    let debiles = amenazas.seniales_de_puntos_debiles().map(lugar);
    let perseguidores = simulacion.rescate.blancos().map(|blanco| blanco.centro);
    let interiores = simulacion
        .incursion
        .blancos()
        .map(|blanco| blanco.centro)
        .filter(|centro| centro.z < -30.0);
    let segador_cercano = amenazas
        .segadores()
        .map(lugar)
        .filter(|segador| segador.z > -220.0 && segador.z < -SEGADOR_DEMASIADO_CERCA)
        .max_by(|uno, otro| uno.z.total_cmp(&otro.z));
    let mut premios = recolectables
        .bidones()
        .chain(recolectables.semillas())
        .map(lugar)
        .filter(|premio| premio.z > -90.0 && premio.z < -3.0);
    let fumigadores = amenazas
        .fumigadores()
        .filter(|fumigador| fumigador.z > -200.0 && fumigador.z < -40.0);
    let flota = amenazas
        .blancos_de_la_flota()
        .filter(|blanco| blanco.z > -220.0 && blanco.z < -30.0);
    if let Some(enemigo) = perseguidores.chain(debiles).chain(interiores).next() {
        return Objetivo::Enemigo(enemigo);
    }
    if let Some(premio) = premios.next() {
        return Objetivo::Premio(premio);
    }
    let yo = simulacion.nave.posicion();
    let silo_delante = simulacion
        .silos
        .transformaciones()
        .map(lugar)
        .filter(|silo| silo.z > -140.0 && silo.z < -25.0)
        .filter(|silo| silo.truncate().distance(yo) < ALCANCE_LATERAL_DEL_SILO)
        .max_by(|uno, otro| uno.z.total_cmp(&otro.z));
    segador_cercano
        .into_iter()
        .chain(fumigadores)
        .chain(flota)
        .chain(blancos_sobre_el_agua(simulacion))
        .chain(silo_delante)
        .next()
        .map_or(Objetivo::Ninguno, Objetivo::Enemigo)
}

pub fn mando_de_punteria(nave: &Nave, blanco: Blanco) -> Vec2 {
    let linea = linea_de_tiro(nave.posicion().extend(0.0), nave.morro());
    let origen = linea.origen;
    let distancia = (origen.z - blanco.centro.z).max(PROFUNDIDAD_MINIMA);
    let cierre = (VELOCIDAD_DEL_LASER * -linea.rumbo.z + blanco.velocidad.z).max(1.0);
    let previsto = blanco.centro + blanco.velocidad * (distancia / cierre);
    let profundidad = (origen.z - previsto.z).max(PROFUNDIDAD_MINIMA);
    mando_para_apuntar((previsto.truncate() - origen.truncate()) / profundidad)
}

pub fn esta_casi_recto(nave: &Nave, tolerancia: f32) -> bool {
    nave.morro().giro_relativo().abs().max_element() <= tolerancia
}

#[cfg(test)]
mod pruebas {
    use super::mando_de_punteria;
    use crate::juego::amenazas::Blanco;
    use crate::juego::arsenal::linea_de_tiro;
    use crate::juego::nave::Nave;
    use glam::{Vec2, Vec3};

    #[test]
    fn apuntando_con_el_morro_la_linea_llega_al_blanco_quieto() {
        let mut nave = Nave::default();
        let blanco = Blanco {
            centro: Vec3::new(9.0, 12.0, -90.0),
            velocidad: Vec3::ZERO,
            radio: 2.0,
        };
        for _ in 0..30 {
            let mando = mando_de_punteria(&nave, blanco);
            assert!(mando.length() < 0.6);
            nave.actualizar(mando, Vec2::ZERO, 1.0 / 60.0);
        }
        let linea = linea_de_tiro(nave.posicion().extend(0.0), nave.morro());
        let paso = linea.punto_a(90.0);
        assert!(paso.truncate().distance(blanco.centro.truncate()) < 2.5);
        assert!(nave.posicion().y < 6.0);
    }
}
