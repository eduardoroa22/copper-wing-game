use glam::Vec3;
#[cfg(test)]
use glam::{Mat4, Quat};

use super::arena::Traslado;
use super::persecucion::FONDO_VISIBLE;

pub struct Impacto {
    pub lugar: Vec3,
    pub fue_destruido: bool,
}

struct Proyectil {
    posicion: Vec3,
    anterior: Vec3,
    velocidad: Vec3,
    vida: f32,
}

#[derive(Default)]
pub struct Proyectiles {
    lista: Vec<Proyectil>,
    forma: Vec3,
    duracion: f32,
}

impl Proyectiles {
    pub fn nuevos(grosor: f32, largo: f32, duracion: f32) -> Self {
        Self {
            lista: Vec::new(),
            forma: Vec3::new(grosor, grosor, largo),
            duracion,
        }
    }

    pub fn lanzar(&mut self, origen: Vec3, velocidad: Vec3) {
        self.lista.push(Proyectil {
            posicion: origen,
            anterior: origen,
            velocidad,
            vida: self.duracion,
        });
    }

    pub fn actualizar(&mut self, delta: f32) {
        for proyectil in &mut self.lista {
            proyectil.anterior = proyectil.posicion;
            proyectil.posicion += proyectil.velocidad * delta;
            proyectil.vida -= delta;
        }
        self.lista
            .retain(|proyectil| proyectil.vida > 0.0 && proyectil.posicion.z <= FONDO_VISIBLE);
    }

    pub fn retirar_si(&mut self, mut impacta: impl FnMut(Vec3) -> bool) {
        self.lista.retain(|proyectil| {
            !proyectil
                .muestras_del_recorrido()
                .into_iter()
                .any(&mut impacta)
        });
    }

    pub fn anclar_al_mundo(&mut self, traslado: &Traslado) {
        for proyectil in &mut self.lista {
            proyectil.posicion = traslado.fijo(proyectil.posicion);
            proyectil.velocidad = traslado.girar(proyectil.velocidad);
        }
    }

    pub fn girar_con_la_nave(&mut self, traslado: &Traslado) {
        for proyectil in &mut self.lista {
            proyectil.posicion = traslado.solidario(proyectil.posicion);
            proyectil.velocidad = traslado.girar(proyectil.velocidad);
        }
    }

    pub fn desviar(&mut self, centro: Vec3, radio: f32) -> Vec<Vec3> {
        let mut rebotes = Vec::new();
        for proyectil in &mut self.lista {
            let afuera = proyectil.posicion - centro;
            let se_acerca = proyectil.velocidad.dot(afuera) < 0.0;
            if se_acerca && afuera.length() <= radio {
                let rumbo = afuera.normalize_or(Vec3::NEG_Z);
                proyectil.velocidad = rumbo * proyectil.velocidad.length();
                rebotes.push(proyectil.posicion);
            }
        }
        rebotes
    }

    pub fn vaciar(&mut self) {
        self.lista.clear();
    }

    pub fn trazos(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.lista.iter().map(|proyectil| {
            let rumbo = proyectil.velocidad.normalize_or(Vec3::Z);
            (proyectil.posicion, rumbo * self.forma.z * 0.5)
        })
    }

    #[cfg(test)]
    pub fn transformaciones(&self) -> impl Iterator<Item = Mat4> + '_ {
        self.lista.iter().map(|proyectil| {
            let rumbo = proyectil.velocidad.normalize_or(Vec3::Z);
            let rotacion = Quat::from_rotation_arc(Vec3::Z, rumbo);
            Mat4::from_scale_rotation_translation(self.forma, rotacion, proyectil.posicion)
        })
    }
}

impl Proyectil {
    fn muestras_del_recorrido(&self) -> [Vec3; 3] {
        [
            self.anterior,
            self.anterior.midpoint(self.posicion),
            self.posicion,
        ]
    }
}

#[cfg(test)]
mod pruebas {
    use super::Proyectiles;
    use glam::Vec3;

    #[test]
    fn un_proyectil_desaparece_al_agotar_su_vida() {
        let mut proyectiles = Proyectiles::nuevos(0.1, 1.0, 0.5);
        proyectiles.lanzar(Vec3::ZERO, Vec3::NEG_Z);
        proyectiles.actualizar(0.4);
        assert_eq!(proyectiles.transformaciones().count(), 1);
        proyectiles.actualizar(0.2);
        assert_eq!(proyectiles.transformaciones().count(), 0);
    }

    #[test]
    fn un_tiro_que_pasa_a_la_nave_desaparece_antes_de_la_camara() {
        let mut proyectiles = Proyectiles::nuevos(0.4, 2.0, 5.0);
        proyectiles.lanzar(Vec3::NEG_Z * 10.0, Vec3::Z * 100.0);
        proyectiles.actualizar(0.1);
        assert_eq!(proyectiles.trazos().count(), 1);
        proyectiles.actualizar(0.05);
        assert_eq!(proyectiles.trazos().count(), 0);
    }

    #[test]
    fn un_proyectil_rapido_no_atraviesa_el_blanco() {
        let mut proyectiles = Proyectiles::nuevos(0.1, 1.0, 5.0);
        proyectiles.lanzar(Vec3::ZERO, Vec3::NEG_Z * 300.0);
        proyectiles.actualizar(1.0 / 60.0);
        let blanco = Vec3::NEG_Z * 2.5;
        proyectiles.retirar_si(|punto| punto.distance(blanco) < 1.0);
        assert_eq!(proyectiles.transformaciones().count(), 0);
    }
}
