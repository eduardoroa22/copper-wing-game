use glam::{Quat, Vec2, Vec3};

use super::adornos::{arbol, cobertizo, copa, farol_de_riego, tanque};
use super::paleta::{
    COBRE, HOJA_CLARA, PASTO, PASTO_OSCURO, ROCA, ROCA_DEL_FONDO, ROCA_OSCURA, SURCO, TIERRA,
    TRIGO, TRIGO_MADURO,
};
use crate::motor::{DatosModelo, Moldeador, Tinte};
use crate::utilidades::Azar;

pub const MEDIDAS_DE_LA_TERRAZA: Vec2 = Vec2::new(36.0, 28.0);
const LADOS_DEL_BORDE: usize = 14;
const GROSOR_DEL_PASTO: f32 = 1.1;
const CAPAS_DE_ROCA: [(f32, f32, f32); 3] =
    [(-4.2, 0.84, 1.4), (-8.5, 0.56, 2.4), (-12.0, 0.3, 2.0)];
const PUNTA_DE_ROCA: f32 = -16.5;
const CAMPO: Vec2 = Vec2::new(22.0, 19.0);
const HILERAS: usize = 6;
const ALTO_DEL_TRIGO: f32 = 1.1;
const PLANTAS_POR_HILERA: usize = 6;

#[derive(Clone, Copy)]
pub enum Cultivo {
    Trigo,
    Huerto,
}

pub fn terraza(cultivo: Cultivo, semilla: u32) -> DatosModelo {
    let mut azar = Azar::nuevo(semilla);
    let mut moldeador = Moldeador::nuevo();
    isla_de_roca(&mut moldeador, &mut azar);
    match cultivo {
        Cultivo::Trigo => {
            hileras_de_trigo(&mut moldeador);
            arbol(&mut moldeador, Vec3::new(-14.5, 0.0, -7.0), 6.5);
            arbol(&mut moldeador, Vec3::new(-14.0, 0.0, 1.5), 4.6);
            cobertizo(&mut moldeador, Vec3::new(14.0, 0.0, -6.5), 4.6, 5.0);
            farol_de_riego(&mut moldeador, Vec3::new(12.5, 0.0, 8.5), 3.4);
        }
        Cultivo::Huerto => {
            hileras_de_huerto(&mut moldeador);
            tanque(&mut moldeador, Vec3::new(-14.0, 0.0, -6.0), 2.0);
            arbol(&mut moldeador, Vec3::new(14.5, 0.0, -6.5), 5.8);
            arbol(&mut moldeador, Vec3::new(15.0, 0.0, 2.0), 4.0);
            farol_de_riego(&mut moldeador, Vec3::new(-12.5, 0.0, 8.5), 3.4);
        }
    }
    moldeador.terminar()
}

fn borde(azar: &mut Azar, escala: f32, altura: f32, desvio: Vec2) -> Vec<Vec3> {
    let medio = MEDIDAS_DE_LA_TERRAZA * 0.5 * escala;
    (0..LADOS_DEL_BORDE)
        .map(|lado| {
            let angulo = lado as f32 / LADOS_DEL_BORDE as f32 * std::f32::consts::TAU;
            let (seno, coseno) = angulo.sin_cos();
            let redondez = (coseno.abs().powi(4) + seno.abs().powi(4)).powf(-0.25);
            let mella = azar.entre(0.9, 1.0);
            let x = coseno * redondez * medio.x * mella + desvio.x;
            let z = -seno * redondez * medio.y * mella + desvio.y;
            Vec3::new(x, altura + azar.entre(-0.6, 0.6) * (1.0 - escala), z)
        })
        .collect()
}

fn isla_de_roca(moldeador: &mut Moldeador, azar: &mut Azar) {
    let cima = borde(azar, 1.0, 0.0, Vec2::ZERO);
    let base_del_pasto: Vec<Vec3> = cima
        .iter()
        .map(|punto| *punto - Vec3::Y * GROSOR_DEL_PASTO)
        .collect();
    moldeador.prisma(PASTO, &base_del_pasto, &cima);
    let mut anterior = base_del_pasto;
    let tintes = [TIERRA, ROCA, ROCA_OSCURA];
    for ((altura, escala, deriva), tinte) in CAPAS_DE_ROCA.into_iter().zip(tintes) {
        let desvio = Vec2::new(azar.entre(-deriva, deriva), azar.entre(-deriva, deriva));
        let capa = borde(azar, escala, altura, desvio);
        let interior = Vec3::Y * altura;
        moldeador.franja(tinte, &capa, &anterior, interior);
        anterior = capa;
    }
    let punta = Vec3::new(azar.entre(-2.0, 2.0), PUNTA_DE_ROCA, azar.entre(-2.0, 2.0));
    let interior = Vec3::Y * (PUNTA_DE_ROCA + 3.0);
    moldeador.abanico(ROCA_DEL_FONDO, &anterior, punta, interior);
}

fn lecho_del_campo(moldeador: &mut Moldeador) {
    moldeador.caja(
        SURCO,
        Vec3::Y * 0.15,
        Vec3::new(CAMPO.x + 1.2, 0.3, CAMPO.y + 1.2),
        Quat::IDENTITY,
    );
    let frente = Vec3::new(0.0, 0.45, CAMPO.y * 0.5 + 1.0);
    moldeador.caja(
        COBRE,
        frente,
        Vec3::new(CAMPO.x + 2.0, 0.5, 0.5),
        Quat::IDENTITY,
    );
}

fn centro_de_hilera(hilera: usize) -> f32 {
    let paso = CAMPO.x / HILERAS as f32;
    -CAMPO.x * 0.5 + paso * (hilera as f32 + 0.5)
}

fn hileras_de_trigo(moldeador: &mut Moldeador) {
    lecho_del_campo(moldeador);
    let medio_ancho = CAMPO.x / HILERAS as f32 * 0.36;
    let medio_fondo = CAMPO.y * 0.5;
    for hilera in 0..HILERAS {
        let x = centro_de_hilera(hilera);
        let tinte: Tinte = if hilera % 2 == 0 { TRIGO } else { TRIGO_MADURO };
        let seccion = |z: f32| {
            [
                Vec3::new(x - medio_ancho, 0.3, z),
                Vec3::new(x + medio_ancho, 0.3, z),
                Vec3::new(x, 0.3 + ALTO_DEL_TRIGO, z),
            ]
        };
        moldeador.prisma(tinte, &seccion(-medio_fondo), &seccion(medio_fondo));
    }
}

fn hileras_de_huerto(moldeador: &mut Moldeador) {
    lecho_del_campo(moldeador);
    let paso = CAMPO.y / PLANTAS_POR_HILERA as f32;
    for hilera in 0..HILERAS {
        let x = centro_de_hilera(hilera);
        for planta in 0..PLANTAS_POR_HILERA {
            let z = -CAMPO.y * 0.5 + paso * (planta as f32 + 0.5);
            let tinte = if (hilera + planta) % 3 == 0 {
                PASTO_OSCURO
            } else {
                HOJA_CLARA
            };
            copa(moldeador, tinte, Vec3::new(x, 0.75, z), 1.05, 1.5);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::{Cultivo, terraza};

    #[test]
    fn las_terrazas_son_low_poly_y_cuelgan_bajo_el_pasto() {
        for cultivo in [Cultivo::Trigo, Cultivo::Huerto] {
            let modelo = terraza(cultivo, 7);
            let pieza = &modelo.piezas[0];
            assert_eq!(modelo.piezas.len(), 1);
            assert!(pieza.vertices.len() / 3 < 900);
            let mas_bajo = pieza
                .vertices
                .iter()
                .map(|vertice| vertice.posicion[1])
                .fold(f32::MAX, f32::min);
            assert!(mas_bajo < -12.0);
        }
    }
}
