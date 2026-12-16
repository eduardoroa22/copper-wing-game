use glam::{Quat, Vec2, Vec3};

use super::materiales::{Chapa, HIERRO, LATON, liso};
use crate::juego::tunel::{LADOS, PERFIL_SILOS, vertice};
use crate::motor::{DatosModelo, Revestidor};

pub const VARIANTES: usize = 4;
const VENTANAS: [&[usize]; VARIANTES] = [&[], &[], &[0, 3], &[0, 3]];
const CHAPAS: [Chapa; VARIANTES] = [Chapa::Cobre, Chapa::Acero, Chapa::Cobre, Chapa::Acero];
const CICLO: [usize; 14] = [0, 0, 0, 0, 2, 2, 0, 1, 1, 1, 1, 3, 3, 1];
const RELIEVE_DEL_ARO: f32 = 0.8;
const FONDO_DEL_ARO: f32 = 1.1;
const PLACA_DEL_ARO: usize = 8;
const MARCO_DE_LA_VENTANA: f32 = 2.2;
const TRAVESANIOS: [f32; 2] = [-0.17, 0.17];
const GROSOR_DEL_TRAVESANIO: f32 = 0.7;
const TUBERIAS: [(usize, f32, f32); 4] = [
    (1, 0.46, 0.85),
    (1, 0.58, 0.45),
    (2, 0.62, 0.6),
    (6, 0.35, 0.7),
];
const PLACA_DE_LA_TUBERIA: usize = 4;
const CARAS_DEL_TUBO: usize = 6;
const SEPARACION_DE_LA_PARED: f32 = 0.1;
const ANCHO_DE_LA_BRIDA: f32 = 1.45;
const FONDO_DE_LA_BRIDA: f32 = 0.9;

struct Pared {
    centro: Vec3,
    ancho: Vec3,
    adentro: Vec3,
    largo: f32,
    giro: Quat,
}

impl Pared {
    fn del_lado(lado: usize) -> Self {
        let inicio = vertice(lado, PERFIL_SILOS.radio);
        let fin = vertice((lado + 1) % LADOS, PERFIL_SILOS.radio);
        let tramo = fin - inicio;
        let centro = inicio.midpoint(fin);
        let ancho = tramo.normalize_or(Vec2::X);
        let normal = ancho.perp();
        let adentro = if normal.dot(centro) > 0.0 {
            -normal
        } else {
            normal
        };
        Self {
            centro: centro.extend(0.0),
            ancho: ancho.extend(0.0),
            adentro: adentro.extend(0.0),
            largo: tramo.length() + PERFIL_SILOS.grosor,
            giro: Quat::from_rotation_z(tramo.to_angle()),
        }
    }

    fn lugar(&self, a_lo_largo: f32, hacia_adentro: f32, fondo: f32) -> Vec3 {
        self.centro + self.ancho * a_lo_largo + self.adentro * hacia_adentro + Vec3::Z * fondo
    }
}

pub fn variante_del_modulo(numero: u32) -> usize {
    CICLO[numero as usize % CICLO.len()]
}

pub fn modulo_de_silo(variante: usize) -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let chapa = CHAPAS[variante];
    for lado in 0..LADOS {
        let pared = Pared::del_lado(lado);
        if VENTANAS[variante].contains(&lado) {
            ventana(&mut revestidor, &pared, chapa);
        } else {
            plancha(&mut revestidor, &pared, chapa, lado + variante);
        }
        aro(&mut revestidor, &pared, chapa);
    }
    for (lado, avance, radio) in TUBERIAS {
        tuberia(&mut revestidor, &Pared::del_lado(lado), avance, radio);
    }
    revestidor.terminar()
}

fn plancha(revestidor: &mut Revestidor, pared: &Pared, chapa: Chapa, fila: usize) {
    revestidor.caja(
        chapa.fila(fila),
        pared.centro,
        Vec3::new(pared.largo, PERFIL_SILOS.grosor, PERFIL_SILOS.fondo),
        pared.giro,
    );
}

fn aro(revestidor: &mut Revestidor, pared: &Pared, chapa: Chapa) {
    let fondo = (PERFIL_SILOS.fondo - FONDO_DEL_ARO) * 0.5;
    for extremo in [-fondo, fondo] {
        revestidor.caja(
            liso(chapa.placa(PLACA_DEL_ARO)),
            pared.lugar(0.0, RELIEVE_DEL_ARO * 0.5, extremo),
            Vec3::new(
                pared.largo,
                PERFIL_SILOS.grosor + RELIEVE_DEL_ARO,
                FONDO_DEL_ARO,
            ),
            pared.giro,
        );
    }
}

fn ventana(revestidor: &mut Revestidor, pared: &Pared, chapa: Chapa) {
    let borde = (pared.largo - MARCO_DE_LA_VENTANA) * 0.5;
    for (indice, extremo) in [-borde, borde].into_iter().enumerate() {
        revestidor.caja(
            chapa.placa(indice + 4),
            pared.lugar(extremo, 0.0, 0.0),
            Vec3::new(MARCO_DE_LA_VENTANA, PERFIL_SILOS.grosor, PERFIL_SILOS.fondo),
            pared.giro,
        );
    }
    for travesanio in TRAVESANIOS {
        revestidor.caja(
            liso(HIERRO),
            pared.lugar(travesanio * pared.largo, 0.0, 0.0),
            Vec3::new(
                GROSOR_DEL_TRAVESANIO,
                GROSOR_DEL_TRAVESANIO,
                PERFIL_SILOS.fondo,
            ),
            pared.giro,
        );
    }
}

fn tuberia(revestidor: &mut Revestidor, pared: &Pared, avance: f32, radio: f32) {
    let a_lo_largo = (avance - 0.5) * pared.largo;
    let hacia_adentro =
        PERFIL_SILOS.grosor * 0.5 + RELIEVE_DEL_ARO + SEPARACION_DE_LA_PARED + radio;
    let medio = PERFIL_SILOS.separacion * 0.5;
    let extremo = |fondo: f32| pared.lugar(a_lo_largo, hacia_adentro, fondo);
    revestidor.tubo(
        liso(Chapa::Cobre.placa(PLACA_DE_LA_TUBERIA)),
        extremo(-medio),
        extremo(medio),
        radio,
        CARAS_DEL_TUBO,
    );
    revestidor.caja(
        liso(LATON),
        extremo(0.0),
        Vec3::new(
            radio * 2.0 * ANCHO_DE_LA_BRIDA,
            radio * 2.0 * ANCHO_DE_LA_BRIDA,
            FONDO_DE_LA_BRIDA,
        ),
        pared.giro,
    );
}

#[cfg(test)]
mod pruebas {
    use super::{CARAS_DEL_TUBO, CICLO, TUBERIAS, VARIANTES, modulo_de_silo, variante_del_modulo};
    use crate::juego::nave::LIMITE_DEL_CAMPO;
    use crate::juego::tunel::PERFIL_SILOS;

    #[test]
    fn los_modulos_respetan_las_ranuras_y_la_zona_de_vuelo() {
        for variante in 0..VARIANTES {
            let modelo = modulo_de_silo(variante);
            let vertices = &modelo.piezas[0].vertices;
            assert!(vertices.len() / 3 < 800);
            let en_la_ranura = vertices
                .iter()
                .filter(|vertice| vertice.posicion[2].abs() > PERFIL_SILOS.fondo * 0.5 + 0.01)
                .count();
            assert_eq!(en_la_ranura, TUBERIAS.len() * CARAS_DEL_TUBO * 6);
            let estorba = vertices.iter().any(|vertice| {
                let [x, y, _] = vertice.posicion;
                x.abs() < LIMITE_DEL_CAMPO.x * 0.75 && y.abs() < LIMITE_DEL_CAMPO.y + 0.5
            });
            assert!(!estorba);
        }
    }

    #[test]
    fn las_ventanas_vuelven_de_vez_en_cuando() {
        let con_ventana = (0..CICLO.len() as u32)
            .filter(|numero| variante_del_modulo(*numero) >= 2)
            .count();
        assert_eq!(con_ventana, 4);
        let cambios_de_chapa = (0..CICLO.len() as u32)
            .filter(|numero| {
                variante_del_modulo(*numero) % 2 != variante_del_modulo(numero + 1) % 2
            })
            .count();
        assert_eq!(cambios_de_chapa, 2);
    }
}
