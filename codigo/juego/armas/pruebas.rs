use glam::{Mat4, Vec3};

use super::drones::Drones;
use super::lanzamisiles::Lanzamisiles;
use super::misiles::{Misiles, mas_calientes};
use super::rayo::Trayecto;
use super::tipos::TipoDeMisil;
use crate::juego::amenazas::Blanco;
use crate::juego::hangar::Aeronave;
use crate::juego::morro::LineaDeTiro;
use crate::juego::sucesos::Suceso;

const CUADRO: f32 = 1.0 / 60.0;
const LINEA: LineaDeTiro = LineaDeTiro {
    origen: Vec3::ZERO,
    rumbo: Vec3::NEG_Z,
};

fn blanco(centro: Vec3) -> Blanco {
    Blanco {
        centro,
        velocidad: Vec3::new(0.0, 0.0, 20.0),
        radio: 1.5,
    }
}

fn nave() -> Mat4 {
    Mat4::from_rotation_y(std::f32::consts::PI) * Mat4::from_scale(Vec3::splat(3.0))
}

#[test]
fn cada_misil_persigue_y_revienta_cerca_de_su_blanco() {
    for tipo in [
        TipoDeMisil::Buscador,
        TipoDeMisil::Enjambre,
        TipoDeMisil::Trueno,
        TipoDeMisil::Racimo,
    ] {
        let mut presa = blanco(Vec3::new(22.0, 10.0, -130.0));
        let mut misiles = Misiles::default();
        misiles.lanzar(tipo, Vec3::ZERO, Vec3::NEG_Z, Some(presa.centro));
        let mut cerca = false;
        for _ in 0..300 {
            presa.centro += presa.velocidad * CUADRO;
            misiles.actualizar(&[presa], 0.0, CUADRO);
            for reventon in misiles.reventar(&[presa]) {
                let alcance = reventon.tipo.ojiva().radio + presa.radio;
                cerca |= reventon.lugar.distance(presa.centro) <= alcance;
            }
        }
        assert!(cerca, "{tipo:?}");
        assert!(misiles.en_vuelo().is_empty());
        assert_eq!(misiles.rastros().count(), 0);
    }
}

#[test]
fn el_racimo_se_abre_en_seis_semillas() {
    let mut misiles = Misiles::default();
    misiles.lanzar(TipoDeMisil::Racimo, Vec3::ZERO, Vec3::NEG_Z, None);
    let mut semillas = 0;
    for _ in 0..70 {
        misiles.actualizar(&[], 0.0, CUADRO);
        let cuantas = misiles
            .en_vuelo()
            .iter()
            .filter(|misil| misil.tipo == TipoDeMisil::Semilla)
            .count();
        semillas = semillas.max(cuantas);
    }
    assert_eq!(semillas, 6);
}

#[test]
fn el_olfato_prefiere_lo_cercano_y_centrado_y_no_mira_atras() {
    let blancos = [
        blanco(Vec3::new(40.0, 0.0, -90.0)),
        blanco(Vec3::new(1.0, 0.0, -80.0)),
        blanco(Vec3::new(0.0, 0.0, 60.0)),
    ];
    let presas = mas_calientes(Vec3::ZERO, Vec3::NEG_Z, &blancos, 0.6, 5);
    assert_eq!(presas.len(), 2);
    assert_eq!(presas[0].centro, blancos[1].centro);
}

#[test]
fn la_salva_vacia_las_alas_y_luego_se_recargan() {
    let mut lanzamisiles = Lanzamisiles::con(Aeronave::Avispa.ficha().lanzaderas);
    let mut misiles = Misiles::default();
    let mut sucesos = Vec::new();
    assert_eq!(lanzamisiles.montados().count(), 6);
    let mut volar = |pide, segundos: f32, lanzamisiles: &mut Lanzamisiles| {
        for cuadro in 0..(segundos / CUADRO) as u32 {
            lanzamisiles.actualizar(pide && cuadro == 0, nave(), LINEA, &[], CUADRO);
            lanzamisiles.soltar(nave(), &mut misiles, CUADRO, &mut sucesos);
        }
        sucesos
            .iter()
            .filter(|suceso| **suceso == Suceso::MisilLanzado)
            .count()
    };
    assert_eq!(volar(true, 1.0, &mut lanzamisiles), 6);
    assert_eq!(lanzamisiles.montados().count(), 0);
    assert_eq!(volar(true, 1.0, &mut lanzamisiles), 6);
    volar(false, 14.0, &mut lanzamisiles);
    assert_eq!(lanzamisiles.montados().count(), 6);
}

#[test]
fn los_drones_salen_disparan_y_vuelven() {
    let mut drones = Drones::con(3);
    let mut sucesos = Vec::new();
    let presa = blanco(Vec3::new(5.0, 2.0, -60.0));
    for cuadro in 0..1200 {
        let quieta = [Blanco {
            velocidad: Vec3::ZERO,
            ..presa
        }];
        drones.actualizar(cuadro == 0, nave(), &quieta, CUADRO, &mut sucesos);
        assert!(drones.fuera().len() <= 3);
    }
    let contar = |buscado| sucesos.iter().filter(|suceso| **suceso == buscado).count();
    assert_eq!(contar(Suceso::DronesFuera), 1);
    assert_eq!(contar(Suceso::DronesVuelven), 1);
    assert!(contar(Suceso::DisparoDeDron) > 40);
    assert!(drones.fuera().is_empty() && drones.recarga() > 0.0);
}

#[test]
fn el_rayo_atraviesa_una_fila_entera() {
    let trayecto = Trayecto {
        origen: Vec3::ZERO,
        rumbo: Vec3::NEG_Z,
    };
    for distancia in [20.0, 60.0, 120.0] {
        assert!(trayecto.toca(Vec3::new(1.0, 0.0, -distancia), 1.5));
    }
    assert!(!trayecto.toca(Vec3::new(9.0, 0.0, -60.0), 1.5));
    assert!(!trayecto.toca(Vec3::new(0.0, 0.0, 30.0), 1.5));
}
