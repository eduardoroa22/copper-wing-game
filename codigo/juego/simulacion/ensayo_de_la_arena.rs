use super::Simulacion;
use crate::juego::arena::InicioDeArena;
use crate::juego::nivel::Sector;
use crate::juego::piloto_de_la_arena::PilotoDeLaArena;
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const TIEMPO_MAXIMO: f32 = 300.0;
const PARTIDAS: u32 = 30;

type Crear = fn(u32) -> PilotoDeLaArena;

#[derive(Debug, Default)]
struct Balance {
    despejo: bool,
    segundos: f32,
    golpes: usize,
    caidas: usize,
    vueltas: usize,
    calores: usize,
    impactos: usize,
    rebotes: usize,
    pelea: f32,
    de_silo: u32,
    de_tiro: u32,
    de_embestida: u32,
}

fn jugar(inicio: InicioDeArena, mut piloto: PilotoDeLaArena) -> Balance {
    let mut simulacion = Simulacion::desde_la_arena(inicio);
    let mut balance = Balance::default();
    let mut llegada_del_jefe = 0.0;
    while balance.segundos < TIEMPO_MAXIMO {
        let entrada = piloto.pilotar(&simulacion);
        let antes = simulacion.bitacora;
        balance.segundos += CUADRO;
        for suceso in simulacion.avanzar(&entrada, CUADRO) {
            match suceso {
                Suceso::GolpeALaNave => balance.golpes += 1,
                Suceso::NaveDerribada => balance.caidas += 1,
                Suceso::VueltaEnU => balance.vueltas += 1,
                Suceso::JefeAparece => llegada_del_jefe = balance.segundos,
                Suceso::JefeSobrecalentado => balance.calores += 1,
                Suceso::ImpactoEnJefe => balance.impactos += 1,
                Suceso::CascoBlindado => balance.rebotes += 1,
                Suceso::JefeDerribado => balance.pelea = balance.segundos - llegada_del_jefe,
                _ => {}
            }
        }
        let ahora = simulacion.bitacora;
        balance.de_silo += ahora.golpes_de_silo.saturating_sub(antes.golpes_de_silo);
        balance.de_tiro += ahora.golpes_de_tiro.saturating_sub(antes.golpes_de_tiro);
        balance.de_embestida += ahora
            .golpes_de_embestida
            .saturating_sub(antes.golpes_de_embestida);
        if matches!(simulacion.nivel.sector(), Sector::Silos | Sector::Incursion) {
            balance.despejo = true;
            break;
        }
    }
    balance
}

#[test]
fn un_piloto_con_buena_mano_despeja_la_arena() {
    let balance = jugar(InicioDeArena::Riel, PilotoDeLaArena::habil(3));
    assert!(balance.despejo, "{balance:?}");
}

#[test]
#[ignore = "medicion de la arena"]
fn ensayo_de_la_arena() {
    let pilotos: [(&str, Crear); 2] = [
        ("Novato", PilotoDeLaArena::novato),
        ("Habil", PilotoDeLaArena::habil),
    ];
    let casos = [InicioDeArena::Riel, InicioDeArena::Nodriza];
    for (inicio, (nombre, crear)) in casos
        .into_iter()
        .flat_map(|caso| pilotos.map(|uno| (caso, uno)))
    {
        println!("{inicio:?}");
        let balances: Vec<Balance> = (0..PARTIDAS)
            .map(|semilla| jugar(inicio, crear(semilla * 31 + 5)))
            .collect();
        let media = |valor: fn(&Balance) -> f32| {
            balances.iter().map(valor).sum::<f32>() / balances.len() as f32
        };
        let mut peleas: Vec<f32> = balances.iter().map(|balance| balance.pelea).collect();
        peleas.sort_by(f32::total_cmp);
        println!(
            "{nombre}: despeja {:.0} %, {:.0} s, {:.1} golpes, {:.2} caidas, {:.1} medias vueltas",
            media(|balance| f32::from(u8::from(balance.despejo))) * 100.0,
            media(|balance| balance.segundos),
            media(|balance| balance.golpes as f32),
            media(|balance| balance.caidas as f32),
            media(|balance| balance.vueltas as f32),
        );
        println!(
            "  pelea {:.0} s ({:.0} a {:.0}), {:.1} calores, {:.1} impactos, {:.1} rebotes",
            media(|balance| balance.pelea),
            peleas.first().copied().unwrap_or_default(),
            peleas.last().copied().unwrap_or_default(),
            media(|balance| balance.calores as f32),
            media(|balance| balance.impactos as f32),
            media(|balance| balance.rebotes as f32),
        );
        println!(
            "  golpes de silo {:.1}, de tiro {:.1}, de embestida {:.1}",
            media(|balance| balance.de_silo as f32),
            media(|balance| balance.de_tiro as f32),
            media(|balance| balance.de_embestida as f32),
        );
    }
}
