use glam::Vec3;

use super::{Estallido, Explosiones};

const TODOS: [Estallido; 11] = [
    Estallido::Bala,
    Estallido::Remache,
    Estallido::Agua,
    Estallido::Chasquido,
    Estallido::Semillero,
    Estallido::Misil,
    Estallido::Trueno,
    Estallido::DerriboChico,
    Estallido::DerriboMediano,
    Estallido::DerriboGrande,
    Estallido::Colosal,
];

#[test]
fn cada_estallido_suelta_particulas_y_se_apaga_solo() {
    for estallido in TODOS {
        let mut explosiones = Explosiones::default();
        explosiones.encender(estallido, Vec3::NEG_Z * 80.0);
        assert!(explosiones.resplandores().count() > 1, "{estallido:?}");
        for _ in 0..300 {
            explosiones.actualizar(0.0, 1.0 / 60.0);
        }
        assert_eq!(explosiones.resplandores().count(), 0, "{estallido:?}");
        assert_eq!(explosiones.cintas().count(), 0, "{estallido:?}");
    }
}

#[test]
fn el_trueno_es_mucho_mayor_que_un_chasquido() {
    let (grande, chico) = (Estallido::Trueno.receta(), Estallido::Chasquido.receta());
    assert!(grande.radio > chico.radio * 4.0);
    assert!(grande.ondas > chico.ondas && grande.metralla > chico.metralla);
}

#[test]
fn nunca_se_pasa_del_maximo_y_en_calidad_baja_hay_menos() {
    let contar = |densidad| {
        let mut explosiones = Explosiones::default();
        explosiones.ajustar_densidad(densidad);
        for _ in 0..30 {
            explosiones.encender(Estallido::Colosal, Vec3::NEG_Z * 80.0);
        }
        explosiones.particulas.cuantas()
    };
    assert_eq!(contar(1.0), 900);
    assert!(contar(0.4) <= 360);
}
