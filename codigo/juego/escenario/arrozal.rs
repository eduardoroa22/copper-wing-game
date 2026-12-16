use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};

use super::barro::{barca, barro};
use super::materiales::{LAMINA_DE_MATERIALES, LATON, ROJO, liso, tabla, veta};
use super::nenufares::mata_de_nenufares;
use super::paleta::LUZ_TEAL;
use crate::motor::{Almacen, DatosModelo, IdModelo, Moldeador, Revestidor, Tinte};
use crate::utilidades::Azar;

const ANCHO: f32 = 68.0;
const LARGO: f32 = 96.0;
const ALTO_DEL_BORDO: f32 = 0.45;
const HONDURA: f32 = 1.2;
const PIE_DE_LOS_PILOTES: f32 = 18.0;
const MEDIO_PIE_DEL_BORDO: f32 = 1.5;
const MEDIA_CIMA_DEL_BORDO: f32 = 0.55;
const TIERRA: Tinte = Tinte::mate([122, 82, 54]);
const HIERBA: Tinte = Tinte::mate([104, 138, 62]);
const VERDES: [Tinte; 3] = [
    Tinte::mate([118, 168, 66]),
    Tinte::mate([146, 188, 80]),
    Tinte::mate([92, 142, 60]),
];
const HILERAS: usize = 11;
const PLANTAS_POR_HILERA: usize = 18;
const HOJAS: usize = 3;
const SEMILLA: u32 = 909;
const ALTO_DEL_POSTE: f32 = 11.0;
const ALTO_DE_LOS_PILOTES: f32 = 7.0;

#[derive(Clone, Copy)]
pub struct ModelosDelArrozal {
    pub bordo: IdModelo,
    pub plantones: IdModelo,
    pub poste: IdModelo,
    pub casa: IdModelo,
    pub farol: IdModelo,
    pub barro: IdModelo,
    pub barca: IdModelo,
    pub nenufares: IdModelo,
}

impl ModelosDelArrozal {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        Self {
            bordo: almacen.crear_malla(&bordo()),
            plantones: almacen.crear_malla(&plantones()),
            poste: almacen.crear_malla_revestida(&poste(), LAMINA_DE_MATERIALES),
            casa: almacen.crear_malla_revestida(&casa(), LAMINA_DE_MATERIALES),
            farol: almacen.crear_malla(&farol()),
            nenufares: almacen.crear_malla(&mata_de_nenufares()),
            barro: almacen.crear_malla(&barro()),
            barca: almacen.crear_malla_revestida(&barca(), LAMINA_DE_MATERIALES),
        }
    }
}

fn lomo(moldeador: &mut Moldeador, desde: Vec3, hasta: Vec3) {
    let lado = (hasta - desde).cross(Vec3::Y).normalize_or(Vec3::X);
    let seccion = |centro: Vec3| {
        [
            centro - lado * MEDIO_PIE_DEL_BORDO - Vec3::Y * HONDURA,
            centro - lado * MEDIA_CIMA_DEL_BORDO + Vec3::Y * ALTO_DEL_BORDO,
            centro + lado * MEDIA_CIMA_DEL_BORDO + Vec3::Y * ALTO_DEL_BORDO,
            centro + lado * MEDIO_PIE_DEL_BORDO - Vec3::Y * HONDURA,
        ]
    };
    let (cerca, lejos) = (seccion(desde), seccion(hasta));
    let interior = desde.midpoint(hasta);
    for (cara, tinte) in [(0, TIERRA), (1, HIERBA), (2, TIERRA)] {
        let esquinas = [cerca[cara], lejos[cara], lejos[cara + 1], cerca[cara + 1]];
        moldeador.poligono(tinte, &esquinas, interior);
    }
}

fn bordo() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let esquina = Vec3::new(-ANCHO * 0.5, 0.0, -LARGO * 0.5);
    lomo(&mut moldeador, esquina, esquina + Vec3::Z * LARGO);
    lomo(&mut moldeador, esquina, esquina + Vec3::X * ANCHO);
    moldeador.terminar()
}

fn plantones() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let mut azar = Azar::nuevo(SEMILLA);
    for hilera in 0..HILERAS {
        for planta in 0..PLANTAS_POR_HILERA {
            let pie = Vec3::new(
                (hilera as f32 + 0.5) / HILERAS as f32 - 0.5,
                0.0,
                (planta as f32 + 0.5) / PLANTAS_POR_HILERA as f32 - 0.5,
            ) * Vec3::new(ANCHO - 8.0, 1.0, LARGO - 8.0);
            let pie = pie + Vec3::new(azar.entre(-0.5, 0.5), -0.2, azar.entre(-0.8, 0.8));
            let tinte = VERDES[azar.indice(VERDES.len())];
            let giro = azar.entre(0.0, TAU);
            for hoja in 0..HOJAS {
                brotar(
                    &mut moldeador,
                    tinte,
                    pie,
                    giro + hoja as f32 * 1.7,
                    &mut azar,
                );
            }
        }
    }
    moldeador.terminar()
}

fn brotar(moldeador: &mut Moldeador, tinte: Tinte, pie: Vec3, giro: f32, azar: &mut Azar) {
    let rumbo = Vec3::new(giro.cos(), 0.0, giro.sin());
    let lado = Vec3::new(-rumbo.z, 0.0, rumbo.x) * 0.17;
    let punta = pie + rumbo * azar.entre(0.4, 0.9) + Vec3::Y * azar.entre(1.0, 1.7);
    let base = [pie - lado, pie + lado, pie + rumbo * 0.2];
    let interior = (base[0] + base[1] + base[2] + punta) / 4.0;
    for cara in 0..3 {
        let esquinas = [base[cara], base[(cara + 1) % 3], punta];
        moldeador.triangulo(tinte, esquinas, interior);
    }
}

fn poste() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let cima = Vec3::Y * ALTO_DEL_POSTE;
    revestidor.tubo(veta(1), -Vec3::Y * PIE_DE_LOS_PILOTES, cima, 0.42, 6);
    for altura in [2.6, 6.4] {
        let nudo = Vec3::Y * altura;
        revestidor.tubo(liso(LATON), nudo, nudo + Vec3::Y * 0.5, 0.56, 6);
    }
    let brazo = Vec3::new(0.0, ALTO_DEL_POSTE - 0.4, 0.0);
    revestidor.caja(tabla(2), brazo, Vec3::new(3.4, 0.4, 0.4), Quat::IDENTITY);
    revestidor.caja(
        liso(ROJO),
        brazo + Vec3::Y * 0.9,
        Vec3::new(0.12, 1.2, 1.3),
        Quat::from_rotation_y(0.3),
    );
    revestidor.terminar()
}

fn casa() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let piso = Vec3::Y * ALTO_DE_LOS_PILOTES;
    for esquina in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let pie = Vec3::new(esquina.0 * 6.0, 0.0, esquina.1 * 4.6);
        revestidor.tubo(
            veta(0),
            pie - Vec3::Y * PIE_DE_LOS_PILOTES,
            pie + piso,
            0.5,
            6,
        );
    }
    revestidor.caja(tabla(3), piso, Vec3::new(16.0, 0.6, 12.5), Quat::IDENTITY);
    let cuarto = Vec3::new(10.5, 5.2, 8.0);
    revestidor.caja(tabla(1), piso + Vec3::Y * 2.9, cuarto, Quat::IDENTITY);
    for lado in [-1.0, 1.0] {
        let centro = piso + Vec3::new(0.0, 7.0, lado * 2.9);
        let caida = Quat::from_rotation_x(lado * 0.62);
        revestidor.caja(liso(LATON), centro, Vec3::new(13.5, 0.5, 7.6), caida);
    }
    let cumbrera = piso + Vec3::Y * 9.1;
    let medio = Vec3::X * 7.2;
    revestidor.tubo(veta(4), cumbrera - medio, cumbrera + medio, 0.45, 6);
    for lado in [-1.0, 1.0] {
        let baranda = piso + Vec3::new(lado * 7.8, 1.4, 0.0);
        revestidor.caja(
            tabla(5),
            baranda,
            Vec3::new(11.5, 0.3, 0.3),
            Quat::from_rotation_y(FRAC_PI_2),
        );
    }
    revestidor.terminar()
}

fn farol() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    moldeador.caja(
        LUZ_TEAL,
        Vec3::ZERO,
        Vec3::new(0.8, 1.1, 0.8),
        Quat::IDENTITY,
    );
    moldeador.terminar()
}

#[cfg(test)]
mod pruebas {
    use super::{ANCHO, LARGO, bordo, casa, plantones, poste};
    use crate::motor::DatosModelo;

    fn triangulos(modelo: &DatosModelo) -> usize {
        modelo
            .piezas
            .iter()
            .map(|pieza| pieza.indices.len() / 3)
            .sum()
    }

    #[test]
    fn las_piezas_del_arrozal_son_ligeras_y_caben_en_su_parcela() {
        assert!(triangulos(&bordo()) < 20);
        assert!(triangulos(&plantones()) < 1_900);
        assert!(triangulos(&poste()) < 100);
        assert!(triangulos(&casa()) < 260);
        for vertice in &plantones().piezas[0].vertices {
            assert!(vertice.posicion[0].abs() < ANCHO * 0.5);
            assert!(vertice.posicion[2].abs() < LARGO * 0.5);
        }
    }
}
