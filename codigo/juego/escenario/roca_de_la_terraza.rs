use glam::{Mat4, Vec3};

const CIMA: f32 = 0.36;
const PERFIL: [(f32, f32); 7] = [
    (-0.5, 0.04),
    (-0.42, 0.14),
    (-0.34, 0.21),
    (-0.1, 0.25),
    (0.08, 0.31),
    (0.22, 0.36),
    (CIMA, 0.375),
];

pub fn salida_de_la_terraza(forma: Mat4, punto: Vec3, radio: f32) -> Option<Vec3> {
    let escala = Vec3::new(
        forma.x_axis.truncate().length(),
        forma.y_axis.truncate().length(),
        forma.z_axis.truncate().length(),
    );
    let local = forma.inverse().transform_point3(punto);
    let margen = radio / escala;
    let hundido = (CIMA + margen.y - local.y) * escala.y;
    if hundido <= 0.0 || local.y <= PERFIL[0].0 {
        return None;
    }
    let lado = media_anchura(local.y.min(CIMA)) + margen.x;
    let (hacia, distancia) = if local.x.abs() > local.z.abs() {
        (Vec3::X * local.x.signum(), local.x.abs())
    } else {
        (Vec3::Z * local.z.signum(), local.z.abs())
    };
    let metido = (lado - distancia) * escala.x;
    if metido <= 0.0 {
        return None;
    }
    Some(if hundido < metido {
        Vec3::Y * hundido
    } else {
        forma.transform_vector3(hacia).normalize_or(Vec3::X) * metido
    })
}

fn media_anchura(altura: f32) -> f32 {
    PERFIL.windows(2).find(|tramo| altura <= tramo[1].0).map_or(
        PERFIL[PERFIL.len() - 1].1,
        |tramo| {
            let ((abajo, estrecho), (arriba, ancho)) = (tramo[0], tramo[1]);
            estrecho + (ancho - estrecho) * (altura - abajo) / (arriba - abajo)
        },
    )
}

#[cfg(test)]
mod pruebas {
    use super::salida_de_la_terraza;
    use crate::juego::escenario::forma_de_la_terraza;
    use glam::Vec3;

    #[test]
    fn la_roca_empuja_por_el_lado_y_la_cima_hacia_arriba() {
        let forma = forma_de_la_terraza(Vec3::ZERO, 60.0, 1.0, 0.7);
        let cima = salida_de_la_terraza(forma, Vec3::new(2.0, -1.0, 3.0), 2.0);
        assert!(cima.is_some_and(|empuje| empuje.y > 2.0 && empuje.x == 0.0));
        let dentro = Vec3::new(18.0, -25.0, 6.0);
        let empuje = salida_de_la_terraza(forma, dentro, 2.0).unwrap_or_default();
        assert!(empuje.y.abs() < 0.01 && empuje.length() > 1.0);
        assert!(salida_de_la_terraza(forma, dentro + empuje * 1.01, 2.0).is_none());
    }

    #[test]
    fn bajo_la_punta_y_al_lado_se_pasa_libre() {
        let forma = forma_de_la_terraza(Vec3::ZERO, 60.0, 1.0, 0.0);
        for libre in [
            Vec3::new(0.0, 6.0, 0.0),
            Vec3::new(40.0, -10.0, 0.0),
            Vec3::new(24.0, -60.0, 0.0),
            Vec3::new(0.0, -80.0, 0.0),
        ] {
            assert!(salida_de_la_terraza(forma, libre, 2.0).is_none(), "{libre}");
        }
    }
}
