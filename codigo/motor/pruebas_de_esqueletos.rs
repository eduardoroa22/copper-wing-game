use glam::{Mat4, Vec3, Vec4};

use super::{Actuacion, Esqueleto, Movimiento, Paleta};
use crate::motor::modelo::DatosModelo;
use crate::motor::recursos::ruta_de_modelo;

const MODELOS_CON_ESQUELETO: [&str; 2] = ["ro_piloto.glb", "mateo.glb"];
const ANIMACIONES: [&[&str]; 2] = [
    &["idle", "jump", "look_around", "run", "walk"],
    &[
        "conducir",
        "contar",
        "despedirse",
        "hablar",
        "idle",
        "reir",
        "saludar",
        "sentarse",
        "walk",
    ],
];

fn cargar(nombre: &str) -> (DatosModelo, Esqueleto) {
    let mut datos = DatosModelo::desde_archivo(&ruta_de_modelo(nombre)).expect("modelo legible");
    let esqueleto = datos.esqueleto.take().expect("modelo con esqueleto");
    (datos, esqueleto)
}

fn actuacion(nombre: &'static str, instante: f32) -> Actuacion {
    Actuacion::de(Movimiento { nombre, instante })
}

fn deformar(datos: &DatosModelo, paleta: &Paleta) -> Vec<Vec3> {
    let mut puntos = Vec::new();
    for pieza in &datos.piezas {
        for (vertice, atadura) in pieza.vertices.iter().zip(&pieza.ataduras) {
            let punto = Vec3::from(vertice.posicion).extend(1.0);
            let total: f32 = atadura.pesos.iter().map(|peso| f32::from(*peso)).sum();
            let movido: Vec4 = atadura
                .huesos
                .iter()
                .zip(&atadura.pesos)
                .map(|(hueso, peso)| {
                    paleta[usize::from(*hueso)] * punto * (f32::from(*peso) / total)
                })
                .sum();
            puntos.push(movido.truncate());
        }
    }
    puntos
}

fn limites(puntos: &[Vec3]) -> (Vec3, Vec3) {
    puntos
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(minimo, maximo), punto| {
            (minimo.min(*punto), maximo.max(*punto))
        })
}

#[test]
fn los_dos_pilotos_traen_sus_animaciones() {
    for (modelo, animaciones) in MODELOS_CON_ESQUELETO.into_iter().zip(ANIMACIONES) {
        let (_, esqueleto) = cargar(modelo);
        assert!((50..=65).contains(&esqueleto.huesos.len()));
        for nombre in animaciones {
            let clip = esqueleto.clip(nombre).expect("animacion presente");
            assert!(clip.fin - clip.inicio > 1.0);
        }
    }
}

#[test]
fn cada_vertice_tiene_huesos_validos_y_peso() {
    for modelo in MODELOS_CON_ESQUELETO {
        let (datos, esqueleto) = cargar(modelo);
        for pieza in &datos.piezas {
            assert_eq!(pieza.vertices.len(), pieza.ataduras.len());
            for atadura in &pieza.ataduras {
                assert!(atadura.pesos.iter().any(|peso| *peso > 0));
                assert!(
                    atadura
                        .huesos
                        .iter()
                        .all(|hueso| usize::from(*hueso) < esqueleto.huesos.len())
                );
            }
        }
    }
}

#[test]
fn en_reposo_la_figura_conserva_la_altura_y_pisa_el_suelo() {
    for modelo in MODELOS_CON_ESQUELETO {
        let (datos, esqueleto) = cargar(modelo);
        for instante in [0.0, 3.0, 7.5, 12.0] {
            let puntos = deformar(&datos, &esqueleto.paleta(&actuacion("idle", instante)));
            let (minimo, maximo) = limites(&puntos);
            assert!(
                (minimo.y + 0.5).abs() < 0.03,
                "{modelo} {instante} {minimo}"
            );
            assert!(
                (maximo.y - 0.5).abs() < 0.05,
                "{modelo} {instante} {maximo}"
            );
        }
    }
}

#[test]
fn las_animaciones_mueven_la_malla_y_son_ciclicas() {
    let (datos, esqueleto) = cargar("ro_piloto.glb");
    let clip = esqueleto.clip("walk").expect("animacion presente");
    let duracion = clip.fin - clip.inicio;
    let poses = [0.0, duracion * 0.25, duracion]
        .map(|instante| deformar(&datos, &esqueleto.paleta(&actuacion("walk", instante))));
    let distancia = |otra: &[Vec3]| {
        poses[0]
            .iter()
            .zip(otra)
            .map(|(uno, otro)| uno.distance(*otro))
            .fold(0.0, f32::max)
    };
    assert!(distancia(&poses[1]) > 0.05);
    assert!(distancia(&poses[2]) < 0.001);
}

#[test]
fn la_mezcla_empieza_en_una_animacion_y_termina_en_la_otra() {
    let (_, esqueleto) = cargar("ro_piloto.glb");
    let quieta = actuacion("idle", 1.0);
    let andando = actuacion("walk", 0.5);
    let iguales = |una: &Paleta, otra: &Paleta| {
        una.iter()
            .zip(otra)
            .all(|(una, otra): (&Mat4, &Mat4)| una.abs_diff_eq(*otra, 1e-4))
    };
    let al_inicio = esqueleto.paleta(&quieta.hacia(andando.base, 0.0));
    let al_final = esqueleto.paleta(&quieta.hacia(andando.base, 1.0));
    assert!(iguales(&al_inicio, &esqueleto.paleta(&quieta)));
    assert!(iguales(&al_final, &esqueleto.paleta(&andando)));
}

#[test]
fn una_animacion_desconocida_deja_la_postura_de_reposo() {
    let (_, esqueleto) = cargar("ro_piloto.glb");
    let paleta = esqueleto.paleta(&actuacion("inexistente", 2.0));
    assert!(paleta.iter().all(|matriz| matriz.is_finite()));
}

#[test]
fn mateo_pilota_sentado_y_el_bucle_no_salta() {
    let (datos, esqueleto) = cargar("mateo.glb");
    let altura = |puntos: &[Vec3]| {
        let (minimo, maximo) = limites(puntos);
        maximo.y - minimo.y
    };
    let de_pie = altura(&deformar(
        &datos,
        &esqueleto.paleta(&actuacion("idle", 1.0)),
    ));
    for nombre in ["conducir", "hablar", "despedirse"] {
        let clip = esqueleto.clip(nombre).expect("animacion presente");
        for paso in 0..6 {
            let instante = (clip.fin - clip.inicio) * paso as f32 / 6.0;
            let puntos = deformar(&datos, &esqueleto.paleta(&actuacion(nombre, instante)));
            assert!(altura(&puntos) < de_pie * 0.95, "{nombre} {instante}");
        }
    }
    for nombre in ["conducir", "hablar"] {
        let clip = esqueleto.clip(nombre).expect("animacion presente");
        let duracion = clip.fin - clip.inicio;
        let [inicio, fin] = [0.0, duracion - 0.005]
            .map(|instante| deformar(&datos, &esqueleto.paleta(&actuacion(nombre, instante))));
        let salto = inicio
            .iter()
            .zip(&fin)
            .map(|(uno, otro)| uno.distance(*otro))
            .fold(0.0, f32::max);
        assert!(salto < 0.02, "{nombre} {salto}");
    }
}
