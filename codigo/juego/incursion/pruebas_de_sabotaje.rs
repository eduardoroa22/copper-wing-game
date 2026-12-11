use glam::{Mat4, Vec2, Vec3};

use super::compuerta::{Compuerta, Ranura};
use super::contrato::{
    ActoInterior, PasoDeIncursion, TERMICO_DE_LA_CAMARA, TERMICO_DE_LA_FUGA, TERMICO_DEL_CONDUCTO,
    TERMICO_NEUTRO,
};
use super::engranaje::{Engranaje, FRENO_DEL_EJE, IMPACTOS_PARA_FRENAR};
use super::escena_de_sabotaje::componer_el_sabotaje_en;
use super::escena_del_conducto::componer_las_paredes;
use super::maquina::Incursion;
use super::modelos_del_interior::{Lienzo, Parte};
use super::obstaculos::ObstaculosInteriores;
use super::regulador::VIDA_DEL_REGULADOR;
use crate::juego::canion::Canion;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::puntaje::Puntaje;
use crate::juego::recolectables::Recolectables;
use crate::juego::simulacion::Simulacion;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;
use crate::motor::{Entrada, Resalte, Resplandor};

const CUADRO: f32 = 1.0 / 60.0;

struct Recursos {
    disparos: Proyectiles,
    recolectables: Recolectables,
    sucesos: Vec<Suceso>,
}

impl Recursos {
    fn nuevos() -> Self {
        Self {
            disparos: Proyectiles::nuevos(0.4, 2.0, 3.0),
            recolectables: Recolectables::nuevos(),
            sucesos: Vec::new(),
        }
    }

    fn paso(&mut self, trampa: Option<Trampa>) -> PasoDeIncursion<'_> {
        PasoDeIncursion {
            delta: CUADRO,
            velocidad_de_avance: 70.0,
            posicion_de_nave: Vec2::ZERO,
            trampa,
            disparos: &mut self.disparos,
            recolectables: &mut self.recolectables,
            sucesos: &mut self.sucesos,
        }
    }
}

#[derive(Default)]
struct Cuenta {
    instancias: usize,
    resplandores: usize,
    reguladores: usize,
}

impl Lienzo for Cuenta {
    fn poner(&mut self, parte: Parte, _forma: Mat4, _resalte: Resalte) {
        self.instancias += 1;
        self.reguladores += usize::from(parte == Parte::Regulador);
    }

    fn brillar(&mut self, _resplandor: Resplandor) {
        self.resplandores += 1;
    }
}

fn segundos_hasta_enfriar(canion: &mut Canion) -> f32 {
    while canion.calor() < 0.9 {
        canion.actualizar(true, CUADRO);
    }
    while canion.calor() > 0.85 {
        canion.actualizar(false, CUADRO);
    }
    let mut segundos = 0.0;
    while canion.calor() > 0.4 {
        canion.actualizar(false, CUADRO);
        segundos += CUADRO;
    }
    segundos
}

#[test]
fn el_calor_del_conducto_enfria_mas_lento_y_nunca_sobrecalienta_solo() {
    let normal = segundos_hasta_enfriar(&mut Canion::default());
    let mut canion = Canion::default();
    let termico = TERMICO_DEL_CONDUCTO;
    canion.fijar_ambiente_termico(termico.factor_de_enfriamiento, termico.calor_minimo);
    let lento = segundos_hasta_enfriar(&mut canion);
    assert!(
        lento / normal > 1.7 && lento / normal < 1.9,
        "{lento} {normal}"
    );
    for cuadro in 0..(60.0 / CUADRO) as u32 {
        canion.actualizar(false, CUADRO);
        assert!(!canion.esta_sobrecalentado());
        assert!(cuadro < 300 || canion.calor() <= termico.calor_minimo + 0.001);
    }
    assert!((canion.calor() - termico.calor_minimo).abs() < 0.001);
    canion.enfriar();
    for _ in 0..60 {
        canion.actualizar(false, CUADRO);
    }
    assert!((canion.calor() - termico.calor_minimo).abs() < 0.001);
}

#[test]
fn cada_acto_tiene_su_ambiente_termico() {
    let mut incursion = Incursion::nueva();
    assert_eq!(incursion.ambiente_termico(), TERMICO_NEUTRO);
    for (acto, termico) in [
        (ActoInterior::Conducto, TERMICO_DEL_CONDUCTO),
        (ActoInterior::Camara, TERMICO_DE_LA_CAMARA),
        (ActoInterior::Fuga, TERMICO_DE_LA_FUGA),
    ] {
        incursion.acto = acto;
        assert_eq!(incursion.ambiente_termico(), termico);
    }
    assert_eq!(TERMICO_DE_LA_CAMARA.calor_minimo, 0.14);
    assert_eq!(TERMICO_DE_LA_FUGA.factor_de_enfriamiento, 0.85);
}

fn cruzar_una_compuerta(hueco: f32) -> (Vec<Suceso>, f32, f32) {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Conducto, 0.0);
    let compuerta = Compuerta::nueva(-4.0, Ranura::Vertical, hueco, 10.0);
    simulacion.incursion.obstaculos.compuertas.push(compuerta);
    let antes = simulacion.nave.casco_restante();
    let mut vistos = Vec::new();
    for _ in 0..30 {
        vistos.extend(simulacion.avanzar(&Entrada::default(), CUADRO));
    }
    (vistos, antes, simulacion.nave.casco_restante())
}

#[test]
fn rozar_el_borde_es_heroico_y_meterse_dentro_cuesta_un_punto() {
    let (sucesos, antes, despues) = cruzar_una_compuerta(-7.76);
    assert!(sucesos.contains(&Suceso::RoceHeroico));
    assert!(!sucesos.contains(&Suceso::GolpeALaNave));
    assert_eq!(antes, despues);
    let mut puntaje = Puntaje::default();
    puntaje.anotar(&[Suceso::RoceHeroico]);
    assert_eq!(puntaje.actual(), 50);
    let (sucesos, antes, despues) = cruzar_una_compuerta(-12.21);
    let golpes = sucesos
        .iter()
        .filter(|suceso| **suceso == Suceso::GolpeALaNave)
        .count();
    assert_eq!(golpes, 1);
    assert!((antes - despues - 0.2).abs() < 0.001);
}

#[test]
fn la_bomba_traba_el_engranaje_y_abre_el_paso() {
    let mut obstaculos = ObstaculosInteriores::default();
    obstaculos
        .engranajes
        .push(Engranaje::nuevo(-60.0, 0.0, 0.9));
    let mut recursos = Recursos::nuevos();
    let trampa = Trampa {
        centro: Vec3::new(4.0, 2.0, -64.0),
        radio: 20.0,
    };
    obstaculos.actualizar(&mut recursos.paso(Some(trampa)), 0.0);
    assert_eq!(recursos.sucesos, [Suceso::EngranajeAtascado]);
    let mut puntaje = Puntaje::default();
    puntaje.anotar(&recursos.sucesos);
    assert_eq!(puntaje.actual(), 300);
    let engranaje = &mut obstaculos.engranajes[0];
    engranaje.z = -0.5;
    let lejos_del_hueco = Vec2::from_angle(std::f32::consts::PI) * 12.0;
    assert!(
        engranaje
            .contacto(lejos_del_hueco.extend(0.0), 1.0)
            .is_none()
    );
    assert!(engranaje.contacto(Vec3::ZERO, 1.0).is_some());
}

#[test]
fn sin_bomba_ocho_disparos_frenan_el_eje_y_siempre_queda_hueco() {
    let mut engranaje = Engranaje::nuevo(-40.0, 1.0, 0.9);
    let antes = engranaje.velocidad();
    for disparo in 1..=IMPACTOS_PARA_FRENAR {
        let frena = engranaje.recibir_en_el_eje(Vec3::new(0.5, 0.0, -40.0), 0.7);
        assert_eq!(frena, Some(disparo == IMPACTOS_PARA_FRENAR));
    }
    assert!(engranaje.velocidad() <= antes * 0.3);
    assert_eq!(engranaje.velocidad(), antes * FRENO_DEL_EJE);
    for paso in 0..48 {
        let mut prueba = Engranaje::nuevo(-0.5, paso as f32 * 0.13, 0.9);
        let hueco = Vec2::from_angle(prueba.angulo_del_hueco_dentro_de(0.0)) * 13.0;
        assert!(prueba.contacto(hueco.extend(0.0), 1.0).is_none());
        let mut prueba = Engranaje::nuevo(-0.5, paso as f32 * 0.13, 0.9);
        let enfrente = -hueco;
        assert!(prueba.contacto(enfrente.extend(0.0), 1.0).is_some());
    }
}

#[test]
fn romper_los_tres_reguladores_cura_y_abre_la_fuga() {
    let mut simulacion = Simulacion::desde_la_incursion(ActoInterior::Camara, 0.0);
    assert_eq!(simulacion.incursion.blancos().count(), 3);
    for _ in 0..3 {
        simulacion.nave.recibir_golpe(Vec2::X);
        for _ in 0..120 {
            simulacion.avanzar(&Entrada::default(), CUADRO);
        }
    }
    let herida = simulacion.nave.casco_restante();
    assert!(simulacion.vida_del_jefe() > 0.99);
    let mut rotos = 0;
    for _ in 0..3 {
        let lugar = simulacion.incursion.camara.reguladores[rotos].nucleo();
        for _ in 0..VIDA_DEL_REGULADOR {
            let baja = simulacion.incursion.recibir_disparo(lugar, 0.7);
            if baja.is_some_and(|baja| baja.suceso == Suceso::ReguladorRoto) {
                rotos += 1;
            }
        }
    }
    assert_eq!(rotos, 3);
    assert_eq!(simulacion.vida_del_jefe(), 0.0);
    let sucesos = simulacion.avanzar(&Entrada::default(), CUADRO);
    assert!(sucesos.contains(&Suceso::AvisoAnexoTres));
    assert!(sucesos.contains(&Suceso::CompuertaDeFuga));
    assert_eq!(simulacion.incursion.acto(), ActoInterior::Fuga);
    assert!((simulacion.nave.casco_restante() - herida - 0.4).abs() < 0.001);
}

#[test]
fn el_guion_del_conducto_siempre_deja_paso_y_cabe_en_su_tiempo() {
    let mut obstaculos = ObstaculosInteriores::default();
    let mut recursos = Recursos::nuevos();
    let mut tiempo = 0.0;
    while tiempo < 33.0 {
        obstaculos.actualizar(&mut recursos.paso(None), tiempo);
        tiempo += CUADRO;
    }
    assert!(obstaculos.compuertas.len() + obstaculos.engranajes.len() <= 4);
    for _ in 0..(5.0 / CUADRO) as u32 {
        obstaculos.actualizar(&mut recursos.paso(None), tiempo);
        tiempo += CUADRO;
    }
    assert!(obstaculos.compuertas.is_empty() && obstaculos.engranajes.is_empty());
    assert!(obstaculos.rodillos.is_empty());
}

fn contar_en(simulacion: &Simulacion) -> Cuenta {
    let mut cuenta = Cuenta::default();
    componer_las_paredes(&simulacion.tunel, 1.0, &mut cuenta);
    componer_el_sabotaje_en(simulacion, &mut cuenta);
    cuenta
}

#[test]
fn el_interior_respeta_el_presupuesto_de_la_escena() {
    let mut pico = Cuenta::default();
    for (acto, segundos) in [
        (ActoInterior::Conducto, 12.5),
        (ActoInterior::Conducto, 28.0),
        (ActoInterior::Camara, 6.0),
    ] {
        let simulacion = Simulacion::desde_la_incursion(acto, segundos);
        let cuenta = contar_en(&simulacion);
        if acto == ActoInterior::Camara {
            assert_eq!(cuenta.reguladores, 3);
        }
        pico.instancias = pico.instancias.max(cuenta.instancias);
        pico.resplandores = pico.resplandores.max(cuenta.resplandores);
    }
    assert!(pico.instancias <= 330, "instancias {}", pico.instancias);
    assert!(
        pico.resplandores <= 100,
        "resplandores {}",
        pico.resplandores
    );
}
