use glam::Vec3;

use super::esfera::{Piel, modelar};
use super::{Estado, Luna};
use crate::motor::{Almacen, IdModelo, Tinte};

const AGUA: Tinte = Tinte::mate([38, 132, 128]);
const ORILLA: Tinte = Tinte::mate([214, 184, 128]);
const TERRAZAS: [Tinte; 5] = [
    Tinte::mate([84, 138, 60]),
    Tinte::mate([124, 170, 70]),
    Tinte::mate([98, 150, 62]),
    Tinte::mate([206, 168, 78]),
    Tinte::mate([142, 186, 88]),
];
const NUBES: [Tinte; 5] = [
    Tinte::mate([86, 124, 128]),
    Tinte::mate([104, 142, 142]),
    Tinte::mate([126, 160, 156]),
    Tinte::mate([152, 178, 170]),
    Tinte::mate([178, 194, 180]),
];
const TIERRA_SECA: [Tinte; 3] = [
    Tinte::mate([92, 64, 52]),
    Tinte::mate([112, 78, 60]),
    Tinte::mate([134, 94, 68]),
];
const ROCA_APAGADA: [Tinte; 3] = [
    Tinte::mate([48, 60, 68]),
    Tinte::mate([58, 72, 78]),
    Tinte::mate([68, 82, 86]),
];
const NIVEL_DEL_MAR: f32 = -0.06;
const ANCHO_DE_LA_ORILLA: f32 = 0.05;
const ALTO_DE_UNA_TERRAZA: f32 = 0.11;
const RELIEVE_DE_UNA_TERRAZA: f32 = 0.014;

#[derive(Clone, Copy)]
pub struct ModelosDeLasLunas {
    verdeluz: IdModelo,
    nublada: IdModelo,
    seca: IdModelo,
    apagada: IdModelo,
}

impl ModelosDeLasLunas {
    pub fn cargar(almacen: &mut Almacen) -> Self {
        Self {
            verdeluz: almacen.crear_malla(&modelar(&Piel {
                divisiones: 5,
                relieve: |punto| 1.0 + RELIEVE_DE_UNA_TERRAZA * terraza(punto),
                tinte: tinte_de_verdeluz,
            })),
            nublada: almacen.crear_malla(&modelar(&Piel {
                divisiones: 5,
                relieve: |punto| 1.0 + 0.012 * remolino(punto),
                tinte: |punto| tono(&NUBES, remolino(punto)),
            })),
            seca: almacen.crear_malla(&modelar(&Piel {
                divisiones: 3,
                relieve: relieve_con_crateres,
                tinte: |punto| tono(&TIERRA_SECA, altura(punto * 1.7)),
            })),
            apagada: almacen.crear_malla(&modelar(&Piel {
                divisiones: 3,
                relieve: relieve_con_crateres,
                tinte: |punto| tono(&ROCA_APAGADA, altura(punto * 1.7)),
            })),
        }
    }

    pub fn de(&self, luna: Luna, estado: Estado) -> IdModelo {
        match (luna, estado) {
            (Luna::Verdeluz, _) => self.verdeluz,
            (Luna::Seca, Estado::SinSenial) => self.seca,
            (_, Estado::SinSenial) => self.apagada,
            _ => self.nublada,
        }
    }
}

fn altura(punto: Vec3) -> f32 {
    let ondas = (punto.x * 3.1 + 0.7).sin() * (punto.y * 2.7 - 0.4).cos()
        + (punto.z * 3.7 + punto.x * 1.3).sin() * 0.7
        + (punto.y * 5.9 + punto.z * 4.1 + 1.9).sin() * 0.35;
    ondas / 2.05
}

fn remolino(punto: Vec3) -> f32 {
    (punto.y * 7.0 + (punto.x * 3.0 + punto.z * 2.0).sin() * 1.4).sin()
}

fn relieve_con_crateres(punto: Vec3) -> f32 {
    let hoyo = (altura(punto * 2.6) - 0.35).max(0.0);
    1.0 + 0.04 * altura(punto * 1.7) - 0.1 * hoyo
}

fn tono(paleta: &[Tinte], valor: f32) -> Tinte {
    let avance = (valor * 0.5 + 0.5).clamp(0.0, 0.999);
    paleta[(avance * paleta.len() as f32) as usize]
}

fn terraza(punto: Vec3) -> f32 {
    ((altura(punto) - NIVEL_DEL_MAR) / ALTO_DE_UNA_TERRAZA)
        .ceil()
        .max(0.0)
}

fn tinte_de_verdeluz(punto: Vec3) -> Tinte {
    let nivel = altura(punto) - NIVEL_DEL_MAR;
    if nivel < 0.0 {
        return AGUA;
    }
    if nivel < ANCHO_DE_LA_ORILLA {
        return ORILLA;
    }
    TERRAZAS[terraza(punto) as usize % TERRAZAS.len()]
}

#[cfg(test)]
mod pruebas {
    use glam::Vec3;

    use super::{AGUA, altura, tinte_de_verdeluz};

    #[test]
    fn verdeluz_tiene_agua_y_tierra() {
        let puntos = (0..400).map(|numero| {
            let giro = numero as f32 * 2.4;
            let y = 1.0 - numero as f32 / 200.0;
            let radio = (1.0 - y * y).max(0.0).sqrt();
            Vec3::new(radio * giro.cos(), y, radio * giro.sin())
        });
        let mojados = puntos
            .inspect(|punto| assert!(altura(*punto).abs() <= 1.0))
            .filter(|punto| tinte_de_verdeluz(*punto) == AGUA)
            .count();
        assert!((60..280).contains(&mojados), "{mojados}");
    }
}
