use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};

const CONTACTOS_VISIBLES: usize = 24;
const BORDE_DE_LA_SENIAL: Vec2 = Vec2::new(0.86, 0.78);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Contacto {
    pub lugar: Vec2,
    pub es_fijo: bool,
    pub es_prioritario: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Radar {
    pub contactos: Vec<Contacto>,
    pub centro_del_cerco: Vec2,
    pub radio_del_cerco: f32,
    pub alerta: f32,
    pub opacidad: f32,
    pub tiempo: f32,
    pub prioridad: Option<Vec3>,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct DatosDelRadar {
    estado: [f32; 4],
    cerco: [f32; 4],
    senial: [f32; 4],
    contactos: [[f32; 4]; CONTACTOS_VISIBLES],
}

impl DatosDelRadar {
    pub fn desde(radar: &Radar, vista_proyeccion: Mat4) -> Self {
        let mut contactos = [[0.0; 4]; CONTACTOS_VISIBLES];
        for (dato, contacto) in contactos.iter_mut().zip(&radar.contactos) {
            *dato = [
                contacto.lugar.x,
                contacto.lugar.y,
                f32::from(contacto.es_fijo),
                f32::from(contacto.es_prioritario),
            ];
        }
        Self {
            estado: [
                radar.opacidad,
                radar.alerta,
                radar.tiempo,
                radar.contactos.len().min(CONTACTOS_VISIBLES) as f32,
            ],
            cerco: [
                radar.centro_del_cerco.x,
                radar.centro_del_cerco.y,
                radar.radio_del_cerco,
                0.0,
            ],
            senial: radar
                .prioridad
                .map_or([0.0; 4], |lugar| senial_de(lugar, vista_proyeccion)),
            contactos,
        }
    }
}

fn senial_de(lugar: Vec3, vista_proyeccion: Mat4) -> [f32; 4] {
    let recorte = vista_proyeccion * lugar.extend(1.0);
    let delante = recorte.w > 0.01;
    let punto = Vec2::new(recorte.x, recorte.y) / recorte.w.abs().max(0.01);
    let dentro = delante && (punto.abs() / BORDE_DE_LA_SENIAL).max_element() <= 1.0;
    if dentro {
        return [punto.x, punto.y, 0.0, 1.0];
    }
    let rumbo = if delante {
        punto
    } else {
        Vec2::new(punto.x, punto.y * 0.25)
    }
    .normalize_or(Vec2::X);
    let alcance = (rumbo.abs() / BORDE_DE_LA_SENIAL).max_element().max(0.01);
    let borde = rumbo / alcance;
    [borde.x, borde.y, 1.0, 1.0]
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::senial_de;
    use crate::motor::Camara;

    #[test]
    fn la_senial_marca_lo_que_se_ve_y_apunta_hacia_lo_que_no() {
        let camara = Camara {
            posicion: Vec3::ZERO,
            objetivo: Vec3::NEG_Z,
            ..Camara::default()
        };
        let vista = camara.vista_proyeccion(16.0 / 9.0);
        let delante = senial_de(Vec3::new(0.0, 0.0, -50.0), vista);
        assert!(delante[0].abs() < 1e-3 && delante[2] == 0.0);
        let a_la_derecha = senial_de(Vec3::new(90.0, 0.0, -20.0), vista);
        assert!(a_la_derecha[0] > 0.8 && a_la_derecha[2] == 1.0);
        let detras_a_la_izquierda = senial_de(Vec3::new(-20.0, 0.0, 60.0), vista);
        assert!(detras_a_la_izquierda[0] < -0.8 && detras_a_la_izquierda[2] == 1.0);
    }
}
