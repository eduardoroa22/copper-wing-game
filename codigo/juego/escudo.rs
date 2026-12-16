use glam::{Mat4, Vec3};

use super::piezas::{DURACION_DEL_DESTELLO, Pieza, Piezas, fuerza_del_destello};

const RADIO_QUE_LO_ROMPE: f32 = 5.0;
const ARCO_CUBIERTO: f32 = 0.45;
const DANIO_SIN_PROTECCION: u32 = 2;
const LUGAR_DE_LA_PLANCHA: Vec3 = Vec3::new(0.0, 0.0, 0.56);
const MEDIDA_DE_LA_PLANCHA: Vec3 = Vec3::new(0.78, 0.78, 1.0);
const SUBIDA_DE_LA_PLANCHA: f32 = 0.62;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Golpe {
    Rebota,
    LoRompe,
    Entra(u32),
}

#[derive(Clone, Copy, Debug)]
pub struct Escudo {
    entero: bool,
    destello: f32,
}

impl Default for Escudo {
    fn default() -> Self {
        Self {
            entero: true,
            destello: 0.0,
        }
    }
}

impl Escudo {
    pub fn apagar(&mut self, delta: f32) {
        self.destello = (self.destello - delta).max(0.0);
    }

    pub fn golpear(&mut self, frente: Vec3, desde_el_centro: Vec3, radio: f32) -> Golpe {
        if !self.entero {
            return Golpe::Entra(DANIO_SIN_PROTECCION);
        }
        if radio >= RADIO_QUE_LO_ROMPE {
            self.entero = false;
            return Golpe::LoRompe;
        }
        let cubierto = frente.dot(desde_el_centro.normalize_or(frente)) > ARCO_CUBIERTO;
        if cubierto {
            self.destello = DURACION_DEL_DESTELLO;
            Golpe::Rebota
        } else {
            Golpe::Entra(DANIO_SIN_PROTECCION)
        }
    }

    pub fn agregar_pieza(&self, cuerpo: Mat4, subida: f32, piezas: &mut Piezas) {
        if !self.entero {
            return;
        }
        let lugar = LUGAR_DE_LA_PLANCHA + Vec3::Y * SUBIDA_DE_LA_PLANCHA * subida;
        piezas.push((
            Pieza::Escudo,
            cuerpo * Mat4::from_translation(lugar) * Mat4::from_scale(MEDIDA_DE_LA_PLANCHA),
            fuerza_del_destello(self.destello),
        ));
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Escudo, Golpe};
    use glam::Vec3;

    #[test]
    fn de_frente_rebota_por_el_costado_entra_y_la_carga_lo_rompe() {
        let mut escudo = Escudo::default();
        let de_frente = Vec3::new(1.0, 0.0, 6.0);
        let costado = Vec3::new(6.0, 0.0, 1.0);
        assert_eq!(escudo.golpear(Vec3::Z, de_frente, 0.7), Golpe::Rebota);
        assert_eq!(escudo.golpear(Vec3::Z, costado, 0.7), Golpe::Entra(2));
        assert_eq!(escudo.golpear(Vec3::Z, de_frente, 10.0), Golpe::LoRompe);
        assert_eq!(escudo.golpear(Vec3::Z, de_frente, 0.7), Golpe::Entra(2));
    }
}
