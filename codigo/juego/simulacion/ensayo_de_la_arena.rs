use glam::{Vec2, Vec3};

use super::Simulacion;
use crate::juego::arena::InicioDeArena;
use crate::juego::nivel::Sector;
use crate::juego::sucesos::Suceso;
use crate::motor::{Entrada, Tecla};
use crate::utilidades::Azar;

const CUADRO: f32 = 1.0 / 60.0;
const TIEMPO_MAXIMO: f32 = 300.0;

struct Piloto {
    azar: Azar,
    reaccion: f32,
    punteria: f32,
    espera: f32,
    palanca: Vec2,
    espera_de_tiro: f32,
}

#[derive(Debug)]
struct Balance {
    despejo: bool,
    segundos: f32,
    golpes: usize,
    caidas: usize,
    vueltas: usize,
}

impl Piloto {
    fn pilotar(&mut self, simulacion: &Simulacion) -> Entrada {
        let mut entrada = Entrada::default();
        self.espera -= CUADRO;
        self.espera_de_tiro -= CUADRO;
        let nave = simulacion.nave.posicion().extend(0.0);
        let blancos = simulacion.blancos_a_tiro();
        let presa = blancos
            .iter()
            .map(|blanco| blanco.centro + blanco.velocidad * (blanco.centro.length() / 240.0))
            .min_by(|uno, otro| costo(*uno).total_cmp(&costo(*otro)));
        let Some(presa) = presa else {
            return entrada;
        };
        let hacia = presa - nave;
        let giro = hacia.x.atan2(-hacia.z);
        let subida = hacia
            .y
            .atan2(hacia.truncate().with_y(0.0).length().max(-hacia.z));
        if self.espera <= 0.0 {
            self.espera = self.reaccion;
            let mut error = || self.azar.entre(-self.punteria, self.punteria);
            let mando = Vec2::new(giro + error(), subida + error()) * 2.6;
            self.palanca = mando.clamp(-Vec2::ONE, Vec2::ONE);
            if giro.abs() > 2.4 && hacia.length() > 60.0 {
                entrada.pulsar(Tecla::KeyC);
            }
        }
        entrada.fijar_palanca(self.palanca);
        let alineado = simulacion.nave.morro().rumbo().angle_between(hacia) < 0.16;
        if alineado && hacia.length() < 260.0 && self.espera_de_tiro <= 0.0 {
            self.espera_de_tiro = 0.32;
            entrada.pulsar(Tecla::Space);
        }
        entrada
    }
}

fn costo(lugar: Vec3) -> f32 {
    lugar.length() * (1.0 + lugar.angle_between(Vec3::NEG_Z))
}

fn jugar(semilla: u32, reaccion: f32, punteria: f32) -> Balance {
    let mut simulacion = Simulacion::desde_la_arena(InicioDeArena::Riel);
    let mut piloto = Piloto {
        azar: Azar::nuevo(semilla),
        reaccion,
        punteria,
        espera: 0.0,
        palanca: Vec2::ZERO,
        espera_de_tiro: 0.0,
    };
    let mut balance = Balance {
        despejo: false,
        segundos: 0.0,
        golpes: 0,
        caidas: 0,
        vueltas: 0,
    };
    while balance.segundos < TIEMPO_MAXIMO {
        let entrada = piloto.pilotar(&simulacion);
        balance.segundos += CUADRO;
        for suceso in simulacion.avanzar(&entrada, CUADRO) {
            match suceso {
                Suceso::GolpeALaNave => balance.golpes += 1,
                Suceso::NaveDerribada => balance.caidas += 1,
                Suceso::VueltaEnU => balance.vueltas += 1,
                _ => {}
            }
        }
        if simulacion.nivel.sector() == Sector::Campos {
            balance.despejo = true;
            break;
        }
    }
    balance
}

#[test]
fn un_piloto_con_buena_mano_despeja_la_arena() {
    let balance = jugar(3, 0.06, 0.02);
    assert!(balance.despejo, "{balance:?}");
}

#[test]
#[ignore = "medicion de la arena"]
fn ensayo_de_la_arena() {
    for (nombre, reaccion, punteria) in [("Novato", 0.35, 0.14), ("Habil", 0.06, 0.02)] {
        let balances: Vec<Balance> = (0..30)
            .map(|semilla| jugar(semilla * 31 + 5, reaccion, punteria))
            .collect();
        let media = |valor: fn(&Balance) -> f32| balances.iter().map(valor).sum::<f32>() / 30.0;
        println!(
            "{nombre}: despeja {:.0} %, {:.0} s, {:.1} golpes, {:.2} caidas, {:.1} medias vueltas",
            media(|balance| f32::from(u8::from(balance.despejo))) * 100.0,
            media(|balance| balance.segundos),
            media(|balance| balance.golpes as f32),
            media(|balance| balance.caidas as f32),
            media(|balance| balance.vueltas as f32),
        );
    }
}
