use glam::{Vec2, Vec3};

pub const DISTANCIA_MINIMA_DE_PASADA: f32 = 6.0;
const RAMPA_DE_FONDO: f32 = 25.0;
const DIRECCION_NULA: f32 = 1e-3;

pub fn apartar_de_la_nave(posicion: Vec3, nave: Vec2, medio_cuerpo: Vec3, lado: Vec2) -> Vec3 {
    let margen = medio_cuerpo + Vec3::splat(DISTANCIA_MINIMA_DE_PASADA);
    let separacion = posicion - nave.extend(0.0);
    let exceso_de_fondo = separacion.z.abs() - margen.z;
    if exceso_de_fondo >= RAMPA_DE_FONDO {
        return posicion;
    }
    let peso = 1.0 - (exceso_de_fondo / RAMPA_DE_FONDO).clamp(0.0, 1.0);
    let lado = lado.normalize_or(Vec2::Y);
    let empuje = empuje_necesario(separacion.truncate(), margen.truncate(), lado);
    posicion + (lado * empuje * peso).extend(0.0)
}

fn empuje_necesario(separacion: Vec2, margen: Vec2, lado: Vec2) -> f32 {
    if separacion.x.abs() >= margen.x || separacion.y.abs() >= margen.y {
        return 0.0;
    }
    let por_eje = |distancia: f32, margen: f32, direccion: f32| {
        if direccion.abs() < DIRECCION_NULA {
            return f32::INFINITY;
        }
        ((margen - distancia * direccion.signum()) / direccion.abs()).max(0.0)
    };
    por_eje(separacion.x, margen.x, lado.x).min(por_eje(separacion.y, margen.y, lado.y))
}

#[cfg(test)]
pub fn distancia_a_la_caja(punto: Vec3, centro: Vec3, medio_cuerpo: Vec3) -> f32 {
    let fuera = ((punto - centro).abs() - medio_cuerpo).max(Vec3::ZERO);
    fuera.length()
}

#[cfg(test)]
mod pruebas {
    use super::{DISTANCIA_MINIMA_DE_PASADA, apartar_de_la_nave, distancia_a_la_caja};
    use crate::utilidades::Azar;
    use glam::{Vec2, Vec3};

    #[test]
    fn nunca_deja_el_cuerpo_a_menos_de_la_distancia_minima() {
        let mut azar = Azar::nuevo(77);
        let lados = [
            Vec2::X,
            Vec2::NEG_X,
            Vec2::Y,
            Vec2::NEG_Y,
            Vec2::new(0.7, -0.7),
        ];
        for _ in 0..4000 {
            let nave = Vec2::new(azar.entre(-34.0, 34.0), azar.entre(-20.0, 20.0));
            let medio_cuerpo = Vec3::new(
                azar.entre(1.0, 18.0),
                azar.entre(1.0, 11.0),
                azar.entre(1.0, 35.0),
            );
            let posicion = Vec3::new(
                azar.entre(-40.0, 40.0),
                azar.entre(-30.0, 30.0),
                azar.entre(-80.0, 60.0),
            );
            let lado = lados[azar.indice(lados.len())];
            let apartada = apartar_de_la_nave(posicion, nave, medio_cuerpo, lado);
            let distancia = distancia_a_la_caja(nave.extend(0.0), apartada, medio_cuerpo);
            assert!(distancia >= DISTANCIA_MINIMA_DE_PASADA - 1e-3);
        }
    }

    #[test]
    fn lo_que_pasa_lejos_no_se_toca() {
        let lejos = Vec3::new(1.0, 0.0, -200.0);
        assert_eq!(
            apartar_de_la_nave(lejos, Vec2::ZERO, Vec3::ONE, Vec2::X),
            lejos
        );
        let al_lado = Vec3::new(12.0, 0.0, 0.0);
        assert_eq!(
            apartar_de_la_nave(al_lado, Vec2::ZERO, Vec3::ONE, Vec2::X),
            al_lado
        );
    }
}
