use glam::{Quat, Vec3};

use super::materiales::{LATON, liso, tabla};
use crate::motor::{DatosModelo, Moldeador, Revestidor, Tinte};
use crate::utilidades::Azar;

const ANCHO: f32 = 66.0;
const LARGO: f32 = 94.0;
const COLUMNAS: usize = 5;
const FILAS: usize = 7;
const ALTO: f32 = 0.42;
const GRIETA: f32 = 0.55;
const BARROS: [Tinte; 4] = [
    Tinte::mate([134, 98, 72]),
    Tinte::mate([118, 84, 62]),
    Tinte::mate([148, 112, 82]),
    Tinte::mate([104, 76, 58]),
];
const SEMILLA: u32 = 611;

pub fn barro() -> DatosModelo {
    let mut moldeador = Moldeador::nuevo();
    let mut azar = Azar::nuevo(SEMILLA);
    let esquinas: Vec<Vec3> = (0..=FILAS)
        .flat_map(|fila| (0..=COLUMNAS).map(move |columna| (fila, columna)))
        .map(|(fila, columna)| {
            let en_el_borde = fila == 0 || fila == FILAS || columna == 0 || columna == COLUMNAS;
            let vaiven = if en_el_borde { 0.0 } else { 3.2 };
            Vec3::new(
                (columna as f32 / COLUMNAS as f32 - 0.5) * ANCHO + azar.entre(-vaiven, vaiven),
                ALTO,
                (fila as f32 / FILAS as f32 - 0.5) * LARGO + azar.entre(-vaiven, vaiven),
            )
        })
        .collect();
    for fila in 0..FILAS {
        for columna in 0..COLUMNAS {
            let primera = fila * (COLUMNAS + 1) + columna;
            let terron = [
                primera,
                primera + 1,
                primera + COLUMNAS + 2,
                primera + COLUMNAS + 1,
            ]
            .map(|indice| esquinas[indice]);
            let centro = terron.iter().copied().sum::<Vec3>() / 4.0;
            let alzado = Vec3::Y * azar.entre(-0.12, 0.2);
            let encogido = terron
                .map(|esquina| esquina + (centro - esquina).normalize_or_zero() * GRIETA + alzado);
            let tinte = BARROS[azar.indice(BARROS.len())];
            moldeador.poligono(tinte, &encogido, centro - Vec3::Y);
        }
    }
    moldeador.terminar()
}

pub fn barca() -> DatosModelo {
    let mut revestidor = Revestidor::nuevo();
    let quilla = [
        Vec3::new(-1.1, -0.9, -4.0),
        Vec3::new(1.1, -0.9, -4.0),
        Vec3::new(1.1, -0.9, 4.0),
        Vec3::new(-1.1, -0.9, 4.0),
    ];
    let borda = [
        Vec3::new(-1.5, 0.9, -7.0),
        Vec3::new(1.5, 0.9, -7.0),
        Vec3::new(1.5, 0.9, 7.0),
        Vec3::new(-1.5, 0.9, 7.0),
    ];
    let panza = [Vec3::new(-2.3, 0.7, 0.0), Vec3::new(2.3, 0.7, 0.0)];
    let dentro = Vec3::Y * 0.2;
    for (lado, medio) in panza.into_iter().enumerate() {
        let (cerca, lejos) = if lado == 0 { (0, 3) } else { (1, 2) };
        let fondo = quilla[cerca].midpoint(quilla[lejos]);
        for punta in [cerca, lejos] {
            let cara = [quilla[punta], fondo, medio, borda[punta]];
            revestidor.cara(tabla(lado + 1), cara, dentro);
        }
    }
    for (una, otra) in [(0, 1), (2, 3)] {
        let cara = [quilla[una], quilla[otra], borda[otra], borda[una]];
        revestidor.cara(tabla(4), cara, dentro);
    }
    revestidor.cara(tabla(0), quilla, Vec3::Y * 5.0);
    for lejania in [-3.4, 0.4, 3.6] {
        let banco = Vec3::new(0.0, 0.35, lejania);
        revestidor.caja(tabla(2), banco, Vec3::new(3.2, 0.2, 0.8), Quat::IDENTITY);
    }
    revestidor.tubo(
        liso(LATON),
        Vec3::new(0.4, 0.5, 6.0),
        Vec3::new(1.6, 3.4, 9.4),
        0.14,
        5,
    );
    revestidor.terminar()
}

#[cfg(test)]
mod pruebas {
    use super::{ANCHO, COLUMNAS, FILAS, LARGO, barca, barro};

    #[test]
    fn el_barro_cubre_su_parcela_y_mira_hacia_arriba() {
        let modelo = barro();
        let pieza = &modelo.piezas[0];
        assert_eq!(pieza.indices.len(), COLUMNAS * FILAS * 6);
        for vertice in &pieza.vertices {
            assert!(vertice.normal[1] > 0.9);
            assert!(vertice.posicion[0].abs() <= ANCHO * 0.5 + 0.1);
            assert!(vertice.posicion[2].abs() <= LARGO * 0.5 + 0.1);
        }
        assert!(barca().piezas[0].indices.len() / 3 < 90);
    }
}
