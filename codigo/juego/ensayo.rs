use super::piloto_de_ensayo::{Destreza, Piloto};
use super::simulacion::Simulacion;
use super::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const DURACION_MAXIMA: f32 = 600.0;
const PARTIDAS_POR_DESTREZA: u32 = 30;

#[derive(Default)]
struct Resumen {
    partidas: f32,
    segundos: f32,
    completaron: f32,
    segundos_hasta_completar: f32,
    puntos: f32,
    golpes_de_silo: f32,
    golpes_de_tiro: f32,
    golpes_de_embestida: f32,
    segadores: f32,
    silos_rotos: f32,
    semillas: f32,
    bidones: f32,
    espantapajaros: f32,
    fumigadores: f32,
    vieron_al_trillador: f32,
    derribaron_al_trillador: f32,
    segundos_contra_el_trillador: f32,
    vieron_a_la_cosechadora: f32,
    vencieron_a_la_cosechadora: f32,
    segundos_contra_la_cosechadora: f32,
}

fn contar(sucesos: &[Suceso], buscado: Suceso) -> f32 {
    sucesos.iter().filter(|suceso| **suceso == buscado).count() as f32
}

fn jugar_una_partida(destreza: Destreza, semilla: u32, resumen: &mut Resumen) {
    let mut simulacion = Simulacion::nueva();
    let mut piloto = Piloto::nuevo(destreza, semilla);
    let mut tiempo = 0.0;
    let mut llegada_del_trillador = None;
    let mut llegada_de_la_cosechadora = None;
    let mut fue_derribada = false;
    let mut completo = false;
    while tiempo < DURACION_MAXIMA && !fue_derribada && !completo {
        let entrada = piloto.pilotar(&simulacion, CUADRO);
        let bitacora = simulacion.bitacora;
        let puntos = simulacion.puntaje.actual();
        let sucesos = simulacion.avanzar(&entrada, CUADRO);
        tiempo += CUADRO;
        fue_derribada = sucesos.contains(&Suceso::NaveDerribada);
        completo = sucesos.contains(&Suceso::CosechadoraVencida);
        if !fue_derribada {
            resumen.puntos += (simulacion.puntaje.actual() - puntos) as f32;
            let ahora = simulacion.bitacora;
            resumen.golpes_de_silo += (ahora.golpes_de_silo - bitacora.golpes_de_silo) as f32;
            resumen.golpes_de_tiro += (ahora.golpes_de_tiro - bitacora.golpes_de_tiro) as f32;
            resumen.golpes_de_embestida +=
                (ahora.golpes_de_embestida - bitacora.golpes_de_embestida) as f32;
        }
        resumen.segadores += contar(&sucesos, Suceso::SegadorDerribado);
        resumen.silos_rotos += contar(&sucesos, Suceso::SiloRoto);
        resumen.semillas += contar(&sucesos, Suceso::SemillaRecogida);
        resumen.bidones += contar(&sucesos, Suceso::BidonRecogido);
        resumen.espantapajaros += contar(&sucesos, Suceso::EspantapajarosDerribado);
        resumen.fumigadores += contar(&sucesos, Suceso::FumigadorDerribado)
            + contar(&sucesos, Suceso::FumigadorDerribadoATiempo);
        if sucesos.contains(&Suceso::JefeAparece) && llegada_del_trillador.is_none() {
            llegada_del_trillador = Some(tiempo);
            resumen.vieron_al_trillador += 1.0;
        }
        if sucesos.contains(&Suceso::JefeDerribado) && resumen_abierto(llegada_del_trillador) {
            resumen.derribaron_al_trillador += 1.0;
            resumen.segundos_contra_el_trillador +=
                tiempo - llegada_del_trillador.unwrap_or(tiempo);
            llegada_del_trillador = Some(f32::NAN);
        }
        if sucesos.contains(&Suceso::CosechadoraLlega) && llegada_de_la_cosechadora.is_none() {
            llegada_de_la_cosechadora = Some(tiempo);
            resumen.vieron_a_la_cosechadora += 1.0;
        }
        if sucesos.contains(&Suceso::CosechadoraVencida)
            && resumen_abierto(llegada_de_la_cosechadora)
        {
            resumen.vencieron_a_la_cosechadora += 1.0;
            resumen.segundos_contra_la_cosechadora +=
                tiempo - llegada_de_la_cosechadora.unwrap_or(tiempo);
            llegada_de_la_cosechadora = Some(f32::NAN);
        }
    }
    resumen.partidas += 1.0;
    resumen.segundos += tiempo;
    if completo {
        resumen.completaron += 1.0;
        resumen.segundos_hasta_completar += tiempo;
    }
}

fn resumen_abierto(llegada: Option<f32>) -> bool {
    llegada.is_some_and(|momento| !momento.is_nan())
}

fn promedio(total: f32, casos: f32) -> f32 {
    if casos > 0.0 { total / casos } else { 0.0 }
}

fn informar(destreza: Destreza, resumen: &Resumen) {
    let partidas = resumen.partidas;
    let minutos = resumen.segundos / 60.0;
    println!("== {destreza:?}: {partidas} partidas, tope {DURACION_MAXIMA} s");
    println!(
        "  duracion media {:.0} s | completan el nivel {:.0} % en {:.0} s | puntos {:.0}",
        promedio(resumen.segundos, partidas),
        100.0 * promedio(resumen.completaron, partidas),
        promedio(resumen.segundos_hasta_completar, resumen.completaron),
        promedio(resumen.puntos, partidas),
    );
    println!(
        "  golpes por minuto: silos {:.2} | tiros {:.2} | embestidas y choques {:.2}",
        promedio(resumen.golpes_de_silo, minutos),
        promedio(resumen.golpes_de_tiro, minutos),
        promedio(resumen.golpes_de_embestida, minutos),
    );
    println!(
        "  por partida: segadores {:.1} | silos rotos {:.1} | semillas {:.1} | bidones {:.1}",
        promedio(resumen.segadores, partidas),
        promedio(resumen.silos_rotos, partidas),
        promedio(resumen.semillas, partidas),
        promedio(resumen.bidones, partidas),
    );
    println!(
        "  derribados por partida: espantapajaros {:.1} | fumigadores {:.1}",
        promedio(resumen.espantapajaros, partidas),
        promedio(resumen.fumigadores, partidas),
    );
    println!(
        "  trillador: lo ven {:.0} % | lo derriban {:.0} % | tardan {:.0} s",
        100.0 * promedio(resumen.vieron_al_trillador, partidas),
        100.0 * promedio(resumen.derribaron_al_trillador, partidas),
        promedio(
            resumen.segundos_contra_el_trillador,
            resumen.derribaron_al_trillador
        ),
    );
    println!(
        "  cosechadora: la ven {:.0} % | la vencen {:.0} % | tardan {:.0} s",
        100.0 * promedio(resumen.vieron_a_la_cosechadora, partidas),
        100.0 * promedio(resumen.vencieron_a_la_cosechadora, partidas),
        promedio(
            resumen.segundos_contra_la_cosechadora,
            resumen.vencieron_a_la_cosechadora
        ),
    );
}

#[test]
#[ignore = "ensayo de dificultad: imprime un informe, no comprueba nada"]
fn ensayo_de_dificultad() {
    for destreza in [Destreza::Quieto, Destreza::Novato, Destreza::Habil] {
        let mut resumen = Resumen::default();
        for partida in 0..PARTIDAS_POR_DESTREZA {
            jugar_una_partida(destreza, 1000 + partida * 7919, &mut resumen);
        }
        informar(destreza, &resumen);
    }
}

#[test]
fn el_piloto_habil_dura_mas_que_la_nave_quieta() {
    let mut quieto = Resumen::default();
    let mut habil = Resumen::default();
    for partida in 0..3 {
        jugar_una_partida(Destreza::Quieto, 50 + partida, &mut quieto);
        jugar_una_partida(Destreza::Habil, 50 + partida, &mut habil);
    }
    assert!(habil.segundos > quieto.segundos);
}
