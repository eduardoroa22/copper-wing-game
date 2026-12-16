use glam::Vec3;

use super::acorazadas::Acorazadas;
use super::acosadoras::Acosadoras;
use super::marco::Marco;
use super::presa::Presa;
use crate::juego::proyectiles::Proyectiles;
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;

struct Vuelo {
    marco: Marco,
    disparos: Proyectiles,
    sucesos: Vec<Suceso>,
    hace_sacacorchos: bool,
}

impl Vuelo {
    fn nuevo() -> Self {
        Self {
            marco: Marco::default(),
            disparos: Proyectiles::nuevos(0.4, 2.0, 60.0),
            sucesos: Vec::new(),
            hace_sacacorchos: false,
        }
    }

    fn avanzar(&mut self, segundos: f32, mut mover: impl FnMut(&mut Presa, &mut Vec<Suceso>)) {
        for _ in 0..(segundos / CUADRO) as u32 {
            let velocidad = self.marco.rumbo() * 49.0;
            self.marco.lugar += velocidad * CUADRO;
            let marco = self.marco;
            let mut presa = Presa {
                marco: &marco,
                lugar: marco.lugar,
                velocidad,
                trampa: None,
                disparos: &mut self.disparos,
                hay_tregua: false,
                hace_sacacorchos: self.hace_sacacorchos,
            };
            mover(&mut presa, &mut self.sucesos);
        }
    }

    fn adelanto(&self, lugar: Vec3) -> f32 {
        self.marco.rumbo().dot(lugar - self.marco.lugar)
    }
}

#[test]
fn la_desgranadora_se_pega_a_la_cola_y_el_sacacorchos_la_hace_pasar_de_largo() {
    let mut vuelo = Vuelo::nuevo();
    let mut acosadoras = Acosadoras::default();
    acosadoras.soltar(Vec3::new(0.0, 6.0, 170.0), Vec3::ZERO);
    vuelo.avanzar(6.0, |presa, sucesos| {
        acosadoras.actualizar(presa, CUADRO, sucesos);
    });
    let lugar = |acosadoras: &Acosadoras| {
        let blanco = acosadoras.blancos().next();
        blanco.map(|(lugar, _, _)| lugar).unwrap_or_default()
    };
    let detras = vuelo.adelanto(lugar(&acosadoras));
    assert!((-70.0..-30.0).contains(&detras), "{detras}");
    vuelo.hace_sacacorchos = true;
    vuelo.avanzar(0.1, |presa, sucesos| {
        acosadoras.actualizar(presa, CUADRO, sucesos);
    });
    assert!(vuelo.sucesos.contains(&Suceso::DesgranadoraPasadaDeLargo));
    vuelo.hace_sacacorchos = false;
    let mut mas_adelante = f32::MIN;
    for _ in 0..40 {
        vuelo.avanzar(0.1, |presa, sucesos| {
            acosadoras.actualizar(presa, CUADRO, sucesos);
        });
        mas_adelante = mas_adelante.max(vuelo.adelanto(lugar(&acosadoras)));
    }
    assert!(mas_adelante > 30.0, "{mas_adelante}");
}

#[test]
fn la_desgranadora_falla_sola_y_acaba_marchandose() {
    let mut vuelo = Vuelo::nuevo();
    let mut acosadoras = Acosadoras::default();
    acosadoras.soltar(Vec3::new(0.0, 6.0, 170.0), Vec3::ZERO);
    let mut paso_delante = false;
    for _ in 0..200 {
        vuelo.avanzar(0.1, |presa, sucesos| {
            acosadoras.actualizar(presa, CUADRO, sucesos);
        });
        let blanco = acosadoras.blancos().next();
        paso_delante |= blanco.is_some_and(|(lugar, _, _)| vuelo.adelanto(lugar) > 20.0);
    }
    assert!(paso_delante);
    vuelo.avanzar(32.0, |presa, sucesos| {
        acosadoras.actualizar(presa, CUADRO, sucesos);
    });
    assert_eq!(acosadoras.cuantas(), 0);
}

#[test]
fn la_empacadora_solo_cede_por_el_costado_o_con_la_carga() {
    let mut acorazadas = Acorazadas::default();
    acorazadas.soltar(Vec3::NEG_Z * 100.0, Vec3::ZERO);
    let golpe = |acorazadas: &mut Acorazadas, desvio: Vec3, radio: f32| {
        acorazadas
            .recibir_disparo(Vec3::NEG_Z * 100.0 + desvio, radio)
            .map(|baja| baja.suceso)
    };
    let (frente, costado) = (Vec3::Z * 6.0, Vec3::X * 6.0);
    assert_eq!(
        golpe(&mut acorazadas, frente, 0.7),
        Some(Suceso::CascoBlindado)
    );
    assert_eq!(
        golpe(&mut acorazadas, costado, 0.7),
        Some(Suceso::ImpactoEnEnemigo)
    );
    assert_eq!(
        golpe(&mut acorazadas, frente, 10.0),
        Some(Suceso::EscudoRoto)
    );
    assert_eq!(
        golpe(&mut acorazadas, frente, 0.7),
        Some(Suceso::ImpactoEnEnemigo)
    );
}
