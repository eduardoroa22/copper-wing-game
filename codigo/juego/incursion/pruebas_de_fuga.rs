use glam::Vec2;

use super::aviso::{AvisoAnexoTres, CABECERA_DEL_ANEXO, DURACION_DEL_ANEXO, RENGLONES_DEL_ANEXO};
use super::contrato::{ActoInterior, DURACION_DE_LA_FUGA, PasoDeIncursion};
use super::escena_de_fuga::resplandores_de_la_fuga;
use super::fuga::{
    ANTICIPO_DE_LAS_VIGAS, FugaInterior, PLAN_DE_VIGAS, PROFUNDIDAD_DE_APARICION,
    REDUCCION_DEL_CHOQUE,
};
use super::torrente::PIEZAS_MAXIMAS;
use crate::juego::cosechadora::Etapa;
use crate::juego::nivel::Sector;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::recolectables::Recolectables;
use crate::juego::simulacion::Simulacion;
use crate::juego::sucesos::Suceso;
use crate::motor::{Calidad, Entrada, Escena};

const CUADRO: f32 = 1.0 / 60.0;
const TEXTO_CANONICO: &str = "AVISO 7-B · ANEXO 3: PRESIÓN DE CARGA COMPROMETIDA. EXPULSIÓN AUTOMÁTICA EN CURSO. GRACIAS POR SU PACIENCIA.";
const VENTANA_SEGURA: f32 = 3.5;
const INSTANCIAS_MAXIMAS: usize = 550;
const RESPLANDORES_MAXIMOS: usize = 160;

struct Banco {
    disparos: Proyectiles,
    recolectables: Recolectables,
    sucesos: Vec<Suceso>,
}

impl Banco {
    fn nuevo() -> Self {
        Self {
            disparos: Proyectiles::nuevos(0.4, 2.0, 1.0),
            recolectables: Recolectables::nuevos(),
            sucesos: Vec::new(),
        }
    }

    fn paso(&mut self) -> PasoDeIncursion<'_> {
        PasoDeIncursion {
            delta: CUADRO,
            velocidad_de_avance: 150.0,
            posicion_de_nave: Vec2::ZERO,
            trampa: None,
            disparos: &mut self.disparos,
            recolectables: &mut self.recolectables,
            sucesos: &mut self.sucesos,
        }
    }
}

fn texto_del_cuerpo(escena: &Escena) -> Option<String> {
    escena
        .textos()
        .get(1)
        .map(|texto| texto.contenido.replace('█', ""))
}

#[test]
fn el_anexo_se_escribe_entero_en_el_tercio_superior_y_se_apaga_a_tiempo() {
    assert_eq!(RENGLONES_DEL_ANEXO.replace('\n', " "), TEXTO_CANONICO);
    let mut aviso = AvisoAnexoTres::default();
    let mut banco = Banco::nuevo();
    aviso.activar();
    let mut anterior = String::new();
    let mut tiempo = 0.0;
    let mut ultimo_secuestro = 0.0;
    while tiempo < 4.0 {
        aviso.actualizar(&mut banco.paso());
        tiempo += CUADRO;
        let Some(secuestro) = aviso.secuestro() else {
            continue;
        };
        assert!(secuestro.compacto);
        ultimo_secuestro = tiempo;
        let mut escena = Escena::default();
        aviso.escribir(&mut escena);
        for texto in escena.textos() {
            assert!(texto.posicion.y > 0.3);
        }
        if let Some(cuerpo) = texto_del_cuerpo(&escena) {
            assert!(RENGLONES_DEL_ANEXO.to_uppercase().starts_with(&cuerpo));
            assert!(cuerpo.len() >= anterior.len());
            anterior = cuerpo;
        }
    }
    assert_eq!(anterior, RENGLONES_DEL_ANEXO);
    assert!(ultimo_secuestro <= DURACION_DEL_ANEXO + CUADRO && DURACION_DEL_ANEXO < 4.0);
    const { assert!(DURACION_DEL_ANEXO <= VENTANA_SEGURA + 0.2) };
    let sonoras = |texto: &str| texto.chars().filter(|letra| !letra.is_whitespace()).count();
    let teclas = banco
        .sucesos
        .iter()
        .filter(|s| **s == Suceso::Teletipo)
        .count();
    assert_eq!(
        teclas,
        sonoras(RENGLONES_DEL_ANEXO) + sonoras(CABECERA_DEL_ANEXO)
    );
}

#[test]
fn el_torrente_adelanta_a_cobre_y_la_salida_se_abre() {
    let mut fuga = FugaInterior::default();
    assert_eq!(fuga.apertura_de_salida(), 0.0);
    fuga.activar();
    let mut banco = Banco::nuevo();
    let mut anterior = 0.0;
    let mut avisos = Vec::new();
    for cuadro in 0..(DURACION_DE_LA_FUGA / CUADRO) as u32 + 2 {
        let antes = banco.sucesos.len();
        fuga.actualizar(&mut banco.paso());
        if banco.sucesos[antes..].contains(&Suceso::ChatarraAvisa) {
            avisos.push(cuadro as f32 * CUADRO);
        }
        assert!(
            fuga.torrente
                .velocidades()
                .all(|velocidad| velocidad.z < -100.0)
        );
        assert!(fuga.apertura_de_salida() >= anterior);
        anterior = fuga.apertura_de_salida();
    }
    assert!(fuga.termino());
    assert_eq!(anterior, 1.0);
    assert_eq!(
        banco
            .sucesos
            .iter()
            .filter(|s| **s == Suceso::SalidaAlCielo)
            .count(),
        1
    );
    assert!((4..=5).contains(&avisos.len()));
    for (aviso, plan) in avisos.iter().zip(PLAN_DE_VIGAS) {
        assert!(*aviso >= VENTANA_SEGURA);
        assert!(plan.paso - aviso >= 1.5);
    }
    assert!(banco.recolectables.semillas().count() > 0);
}

#[test]
fn una_viga_golpea_una_vez_con_caja_reducida() {
    let plan = PLAN_DE_VIGAS[0];
    let mut fuga = FugaInterior::default();
    fuga.activar();
    let mut banco = Banco::nuevo();
    while fuga.vigas.is_empty() {
        fuga.actualizar(&mut banco.paso());
    }
    let borde = plan.centro + Vec2::new(0.0, plan.medio.y * 0.85 + 1.0);
    let dentro = plan.centro + Vec2::new(0.0, plan.medio.y * REDUCCION_DEL_CHOQUE * 0.5);
    let mut golpes = 0;
    let mut roces = 0;
    for _ in 0..((ANTICIPO_DE_LAS_VIGAS + 0.5) / CUADRO) as u32 {
        fuga.actualizar(&mut banco.paso());
        roces += usize::from(fuga.evaluar_choque(borde.extend(0.0), 1.0).is_some());
        golpes += usize::from(fuga.evaluar_choque(dentro.extend(0.0), 1.0).is_some());
    }
    assert_eq!(roces, 0);
    assert_eq!(golpes, 1);
    const { assert!(PROFUNDIDAD_DE_APARICION <= -150.0 * 1.5) };
}

#[test]
fn al_cruzar_la_compuerta_la_cosechadora_se_retira_y_llueven_semillas() {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Fuga, 0.0);
    let entrada = Entrada::default();
    let mut vistos = Vec::new();
    for _ in 0..((DURACION_DE_LA_FUGA + 2.0) / CUADRO) as u32 {
        vistos.extend(simulacion.avanzar(&entrada, CUADRO));
    }
    let salida = vistos.iter().position(|s| *s == Suceso::SalidaAlCielo);
    let vencida = vistos.iter().position(|s| *s == Suceso::CosechadoraVencida);
    assert!(salida.is_some() && salida < vencida);
    assert_eq!(simulacion.incursion.acto(), ActoInterior::Inactivo);
    assert_eq!(simulacion.nivel.sector(), Sector::Final);
    assert_eq!(
        simulacion.amenazas.etapa_de_la_cosechadora(),
        Etapa::Retirada
    );
    assert!(simulacion.efectos.semillas().count() > 10);
    assert!(resplandores_de_la_fuga(&simulacion).count() >= 20);
}

fn instancias(simulacion: &Simulacion) -> usize {
    let tunel = &simulacion.tunel;
    let fuga = &simulacion.incursion.fuga;
    let efectos = &simulacion.efectos;
    let recolectables = &simulacion.recolectables;
    1 + tunel.paneles(true).count()
        + tunel.paneles(false).count()
        + tunel.luces().count()
        + fuga.torrente.transformaciones(true).count()
        + fuga.torrente.transformaciones(false).count()
        + fuga.vigas.len() * 3
        + recolectables.semillas().count()
        + recolectables.bidones().count()
        + efectos.chispas().count()
        + efectos.estela().count()
}

fn resplandores(simulacion: &Simulacion) -> usize {
    let brillos_del_tunel = simulacion
        .tunel
        .luces()
        .step_by(2)
        .filter(|luz| (-120.0..6.0).contains(&luz.w_axis.z))
        .count();
    1 + brillos_del_tunel
        + resplandores_de_la_fuga(simulacion).count()
        + simulacion.recolectables.brillos().count()
        + simulacion.efectos.brillos().count()
}

#[test]
fn la_fuga_cabe_en_el_presupuesto_y_respeta_la_calidad() {
    let mut picos = Vec::new();
    for calidad in [Calidad::Alto, Calidad::Medio, Calidad::Bajo] {
        let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Fuga, 0.0);
        simulacion.aplicar_presupuesto(calidad.presupuesto());
        let entrada = Entrada::default();
        let (mut pico_de_instancias, mut pico_de_resplandores, mut pico_del_torrente) = (0, 0, 0);
        for _ in 0..(DURACION_DE_LA_FUGA / CUADRO) as u32 {
            simulacion.avanzar(&entrada, CUADRO);
            pico_de_instancias = pico_de_instancias.max(instancias(&simulacion));
            pico_de_resplandores = pico_de_resplandores.max(resplandores(&simulacion));
            let torrente = &simulacion.incursion.fuga.torrente;
            let piezas =
                torrente.transformaciones(true).count() + torrente.transformaciones(false).count();
            pico_del_torrente = pico_del_torrente.max(piezas);
        }
        println!(
            "{calidad:?}: {pico_de_instancias} instancias, {pico_de_resplandores} resplandores, {pico_del_torrente} piezas"
        );
        assert!(pico_de_instancias <= INSTANCIAS_MAXIMAS);
        assert!(pico_de_resplandores <= RESPLANDORES_MAXIMOS);
        let tope = (PIEZAS_MAXIMAS as f32 * calidad.presupuesto().densidad_de_particulas).round();
        assert!(pico_del_torrente as f32 <= tope);
        picos.push(pico_del_torrente);
    }
    assert!(picos[0] > picos[1] && picos[1] > picos[2]);
}

#[test]
fn el_punto_seguro_de_la_fuga_saca_a_la_nave_de_cada_viga() {
    let mut fuga = FugaInterior::default();
    let mut banco = Banco::nuevo();
    fuga.activar();
    for plan in PLAN_DE_VIGAS {
        while fuga.vigas.iter().all(|viga| viga.plan.paso != plan.paso) {
            fuga.actualizar(&mut banco.paso());
        }
        let viga = fuga.vigas.iter().find(|viga| viga.plan.paso == plan.paso);
        let alcance = viga.map_or(0.0, |viga| viga.profundidad - 1.0);
        let seguro = fuga
            .punto_seguro(plan.centro, alcance)
            .unwrap_or(plan.centro);
        let hueco = (seguro - plan.centro).abs() - plan.medio * REDUCCION_DEL_CHOQUE;
        assert!(hueco.max_element() > 1.0, "{seguro:?} {hueco:?}");
    }
}
