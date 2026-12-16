use super::nivel::{Aguamansa, Nivel, Sector};
use super::piloto_de_ensayo::{Destreza, Piloto};
use super::simulacion::Simulacion;
use super::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const DURACION_MAXIMA: f32 = 640.0;
const PARTIDAS: u32 = 60;

#[derive(Default, Debug)]
struct Resumen {
    espejos: u32,
    laguna: u32,
    patas: u32,
    deposito: u32,
    segundos_del_jefe: u32,
    golpes_del_jefe: u32,
    completas: u32,
    golpes: u32,
    golpes_en_las_esclusas: u32,
    puntos: u32,
    trasplantadoras: u32,
    achicadoras: u32,
    esclusas: u32,
    semillas: u32,
    agua: u32,
}

fn jugar(destreza: Destreza, semilla: u32, resumen: &mut Resumen) -> bool {
    let mut simulacion = Simulacion::en(Nivel::de(&Aguamansa, false));
    let mut piloto = Piloto::nuevo(destreza, semilla);
    let mut vio_las_esclusas = false;
    let mut llegada = None;
    for cuadro in 0..(DURACION_MAXIMA / CUADRO) as u32 {
        let entrada = piloto.pilotar(&simulacion, CUADRO);
        let sucesos = simulacion.avanzar(&entrada, CUADRO);
        let cuantos = |buscado| sucesos.iter().filter(|uno| **uno == buscado).count() as u32;
        let golpes = cuantos(Suceso::GolpeALaNave) + cuantos(Suceso::NaveDerribada);
        if simulacion.nivel.sector() == Sector::Esclusas {
            vio_las_esclusas = true;
            resumen.golpes_en_las_esclusas += golpes;
        }
        if simulacion.nivel.sector() == Sector::Laguna {
            resumen.golpes_del_jefe += golpes;
        }
        if sucesos.contains(&Suceso::DrenadoraLlega) {
            llegada = Some(cuadro);
            resumen.laguna += 1;
        }
        resumen.patas += cuantos(Suceso::DrenadoraSeLevanta);
        resumen.deposito += cuantos(Suceso::DrenadoraCae);
        resumen.golpes += golpes;
        resumen.trasplantadoras += cuantos(Suceso::TrasplantadoraDerribada);
        resumen.achicadoras += cuantos(Suceso::AchicadoraRota);
        resumen.esclusas += cuantos(Suceso::EsclusaAbierta);
        resumen.semillas += cuantos(Suceso::SemillaRecogida);
        resumen.agua += cuantos(Suceso::AguaEmbestida);
        let completa = simulacion.nivel.esta_terminado();
        if completa || sucesos.contains(&Suceso::NaveDerribada) {
            resumen.espejos += u32::from(vio_las_esclusas);
            resumen.completas += u32::from(completa);
            if let (Some(llegada), true) = (llegada, completa) {
                resumen.segundos_del_jefe += (cuadro - llegada) / 60;
            }
            resumen.puntos += simulacion.puntaje.actual();
            return completa;
        }
    }
    false
}

#[test]
#[ignore = "ensayo de dificultad: imprime un informe, no comprueba nada"]
fn ensayo_de_dificultad_de_aguamansa() {
    for destreza in [Destreza::Quieto, Destreza::Novato, Destreza::Habil] {
        let mut resumen = Resumen::default();
        for partida in 0..PARTIDAS {
            jugar(destreza, 1000 + partida * 7919, &mut resumen);
        }
        println!("== {destreza:?}: {PARTIDAS} partidas {resumen:?}");
    }
}

#[test]
fn un_piloto_habil_cruza_los_espejos_y_las_esclusas() {
    let mut resumen = Resumen::default();
    let completas = [11, 22, 33]
        .into_iter()
        .filter(|semilla| jugar(Destreza::Habil, *semilla, &mut resumen))
        .count();
    assert!(completas >= 2, "{resumen:?}");
    assert!(resumen.esclusas > 0);
}

#[test]
#[ignore = "ensayo de las maquinas flotantes: imprime un informe, no comprueba nada"]
fn ensayo_de_las_maquinas_flotantes() {
    for destreza in [Destreza::Novato, Destreza::Habil] {
        let mut rotas = [0, 0];
        let mut segundos = [0.0, 0.0];
        for partida in 0..PARTIDAS {
            let mut simulacion = Simulacion::entre_las_bombas();
            let mut piloto = Piloto::nuevo(destreza, 1000 + partida * 7919);
            for cuadro in 0..(26.0 / CUADRO) as u32 {
                let entrada = piloto.pilotar(&simulacion, CUADRO);
                for suceso in simulacion.avanzar(&entrada, CUADRO) {
                    let cual = match suceso {
                        Suceso::AchicadoraRota => 0,
                        Suceso::TrasplantadoraDerribada => 1,
                        _ => continue,
                    };
                    rotas[cual] += 1;
                    segundos[cual] += cuadro as f32 * CUADRO;
                }
            }
        }
        for (nombre, cual) in [("achicadora", 0), ("trasplantadora", 1)] {
            let media = segundos[cual] / rotas[cual].max(1) as f32;
            println!(
                "== {destreza:?} {nombre}: {} de {PARTIDAS}, a los {media:.1} s",
                rotas[cual]
            );
        }
    }
}
