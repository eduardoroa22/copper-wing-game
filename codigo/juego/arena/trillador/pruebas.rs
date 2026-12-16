use glam::{Mat4, Vec3};

use super::conducta::{Estado, Trillador, VIDA};
use crate::juego::arena::marco::Marco;
use crate::juego::arena::presa::Presa;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;
use crate::juego::trampa::Trampa;

const CUADRO: f32 = 1.0 / 60.0;
const FRENTE: Vec3 = Vec3::new(0.0, 0.15, 0.5);
const ESPALDA: Vec3 = Vec3::new(0.0, 0.2, -0.47);

struct Duelo {
    jefe: Trillador,
    marco: Marco,
    disparos: Proyectiles,
    trampa: Option<Trampa>,
    sucesos: Vec<Suceso>,
    reloj: f32,
}

impl Duelo {
    fn nuevo() -> Self {
        Self {
            jefe: Trillador::llegando_a(Vec3::new(0.0, 22.0, -390.0), Vec3::ZERO),
            marco: Marco::default(),
            disparos: Proyectiles::nuevos(0.4, 2.0, 5.0),
            trampa: None,
            sucesos: Vec::new(),
            reloj: 0.0,
        }
    }

    fn avanzar(&mut self) {
        let mut presa = Presa {
            marco: &self.marco,
            lugar: Vec3::ZERO,
            velocidad: Vec3::ZERO,
            trampa: self.trampa,
            disparos: &mut self.disparos,
            hay_tregua: false,
            hace_sacacorchos: false,
        };
        self.jefe.actualizar(&mut presa, CUADRO, &mut self.sucesos);
        self.reloj += CUADRO;
    }

    fn volar(&mut self, segundos: f32) {
        for _ in 0..(segundos / CUADRO) as u32 {
            self.avanzar();
        }
    }

    fn hasta(&mut self, suceso: Suceso) -> f32 {
        let vistos = self.veces(suceso);
        while self.veces(suceso) == vistos {
            assert!(self.reloj < 120.0, "nunca llega {suceso:?}");
            self.avanzar();
        }
        self.reloj
    }

    fn veces(&self, suceso: Suceso) -> usize {
        self.sucesos.iter().filter(|otro| **otro == suceso).count()
    }

    fn con_el_nucleo_abierto() -> Self {
        let mut duelo = Self::nuevo();
        duelo.hasta(Suceso::JefeSobrecalentado);
        duelo.volar(1.0);
        duelo
    }

    fn disparar_a(&mut self, local: Vec3) -> (Option<Suceso>, u32) {
        let antes = self.jefe.vida_restante();
        let punto = self.jefe.postura.al_mundo(local);
        let suceso = self.jefe.recibir_disparo(punto, 0.3);
        let danio = (antes - self.jefe.vida_restante()) * VIDA as f32;
        (suceso, danio.round() as u32)
    }
}

#[test]
fn vuela_horizontal_de_frente_y_solo_gira_el_rodillo() {
    let mut duelo = Duelo::nuevo();
    duelo.volar(3.0);
    let antes = duelo.jefe.formas();
    duelo.volar(0.2);
    let ahora = duelo.jefe.formas();
    let arriba = ahora.cuerpo.y_axis.truncate().normalize();
    let frente = ahora.cuerpo.z_axis.truncate().normalize();
    assert!(arriba.y > 0.97, "{arriba}");
    assert!(frente.dot(-duelo.jefe.lugar().normalize()) > 0.9);
    let eje_del_cuerpo = ahora.cuerpo.x_axis.truncate().normalize();
    let eje_del_rodillo = ahora.rodillo.x_axis.truncate().normalize();
    assert!(eje_del_cuerpo.dot(eje_del_rodillo) > 0.999);
    let giro = |antes: Mat4, ahora: Mat4| {
        let antes = antes.y_axis.truncate();
        antes.angle_between(ahora.y_axis.truncate())
    };
    let giro_del_cuerpo = giro(antes.cuerpo, ahora.cuerpo);
    let giro_del_rodillo = giro(antes.rodillo, ahora.rodillo);
    assert!(giro_del_cuerpo < 0.1 && giro_del_rodillo > 0.5);
}

#[test]
fn avisa_mas_de_un_segundo_y_embiste_en_linea_recta() {
    let mut duelo = Duelo::nuevo();
    let aviso = duelo.hasta(Suceso::JefeAcelera);
    assert_eq!(duelo.jefe.furia(), 0.0);
    let arranque = duelo.hasta(Suceso::JefeEmbiste);
    assert!(arranque - aviso >= 1.0);
    assert_eq!(duelo.jefe.furia(), 1.0);
    let rumbo = duelo.jefe.rumbo();
    let salida = duelo.jefe.lugar();
    while duelo.jefe.estado() == Estado::Embestida {
        duelo.avanzar();
        let sigue = duelo.jefe.estado() == Estado::Embestida;
        assert!(!sigue || duelo.jefe.rumbo().angle_between(rumbo) < 1e-3);
    }
    let recorrido = duelo.jefe.lugar() - salida;
    assert!(recorrido.length() > 120.0);
    assert!(recorrido.normalize().dot(rumbo) > 0.99);
    assert!(salida.cross(rumbo).length() < 12.0);
}

#[test]
fn tras_dos_embestidas_falladas_se_recalienta_y_abre_el_nucleo() {
    let mut duelo = Duelo::nuevo();
    assert!(duelo.jefe.senial_del_nucleo().is_none());
    let calor = duelo.hasta(Suceso::JefeSobrecalentado);
    assert_eq!(duelo.veces(Suceso::JefeEmbiste), 2);
    assert_eq!(duelo.veces(Suceso::JefeLanzaPuas), 3);
    assert_eq!(duelo.disparos.transformaciones().count(), 21);
    duelo.volar(1.0);
    assert!(duelo.jefe.nucleo_expuesto());
    let quieto = duelo.jefe.lugar();
    duelo.volar(4.0);
    assert!(duelo.jefe.lugar().distance(quieto) < 25.0);
    assert!(duelo.jefe.senial_del_nucleo().is_some());
    duelo.volar(4.0);
    assert!(!duelo.jefe.nucleo_expuesto());
    assert!(duelo.reloj - calor > 8.0);
    assert_eq!(duelo.jefe.estado(), Estado::Acecho);
}

#[test]
fn una_embestida_que_acierta_no_cuenta_como_fallada() {
    let mut duelo = Duelo::nuevo();
    duelo.hasta(Suceso::JefeEmbiste);
    duelo.jefe.anotar_embestida_acertada();
    duelo.hasta(Suceso::JefeEmbiste);
    duelo.volar(4.0);
    assert_eq!(duelo.veces(Suceso::JefeSobrecalentado), 0);
    duelo.hasta(Suceso::JefeSobrecalentado);
    assert_eq!(duelo.veces(Suceso::JefeEmbiste), 3);
}

#[test]
fn el_blindaje_aguanta_y_el_nucleo_recibe_el_danio_de_verdad() {
    let mut duelo = Duelo::con_el_nucleo_abierto();
    let (suceso, al_blindaje) = duelo.disparar_a(FRENTE);
    assert_eq!(suceso, Some(Suceso::CascoBlindado));
    let (_, a_la_espalda) = duelo.disparar_a(ESPALDA);
    let nucleo = duelo.jefe.senial_del_nucleo().unwrap_or_default();
    let antes = duelo.jefe.vida_restante();
    let suceso = duelo.jefe.recibir_disparo(nucleo, 0.3);
    let al_nucleo = (antes - duelo.jefe.vida_restante()) * VIDA as f32;
    assert_eq!(suceso, Some(Suceso::ImpactoEnJefe));
    assert_eq!(al_blindaje, 1);
    assert!(a_la_espalda > al_blindaje);
    assert!(al_nucleo >= 15.0 * al_blindaje as f32);
}

#[test]
fn el_nucleo_se_cierra_antes_de_perder_media_vida() {
    let mut duelo = Duelo::con_el_nucleo_abierto();
    let nucleo = duelo.jefe.senial_del_nucleo().unwrap_or_default();
    for _ in 0..40 {
        duelo.jefe.recibir_disparo(nucleo, 0.3);
    }
    assert!(duelo.jefe.vida_restante() > 0.5);
    assert!(!duelo.jefe.nucleo_expuesto());
    duelo.volar(0.6);
    assert_eq!(duelo.jefe.estado(), Estado::Acecho);
}

#[test]
fn cae_cuando_se_le_acaba_la_vida() {
    let mut duelo = Duelo::nuevo();
    duelo.volar(3.0);
    let mut ultimo = None;
    for _ in 0..VIDA {
        ultimo = duelo.disparar_a(FRENTE).0;
    }
    assert_eq!(ultimo, Some(Suceso::JefeDerribado));
}

#[test]
fn una_bomba_semilla_en_plena_embestida_lo_recalienta() {
    let mut duelo = Duelo::nuevo();
    duelo.hasta(Suceso::JefeEmbiste);
    duelo.volar(0.3);
    duelo.trampa = Some(Trampa {
        centro: duelo.jefe.lugar(),
        radio: 24.0,
    });
    duelo.avanzar();
    assert_eq!(duelo.veces(Suceso::JefeSobrecalentado), 1);
    assert_eq!(duelo.veces(Suceso::JefeEmbiste), 1);
}

#[test]
fn no_destella_mas_de_tres_veces_por_segundo() {
    let mut duelo = Duelo::con_el_nucleo_abierto();
    let mut destellos = 0;
    let mut encendido = false;
    for _ in 0..60 {
        duelo.disparar_a(ESPALDA);
        duelo.avanzar();
        let ahora = duelo.jefe.destella();
        destellos += u32::from(ahora && !encendido);
        encendido = ahora;
    }
    assert!((1..=3).contains(&destellos), "{destellos}");
}
