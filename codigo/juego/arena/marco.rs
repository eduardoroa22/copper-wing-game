use glam::{Mat4, Quat, Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Marco {
    pub lugar: Vec3,
    pub guiniada: f32,
    pub cabeceo: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Traslado {
    giro: Quat,
    paso: Vec3,
    recentrado: Vec3,
}

impl Marco {
    pub fn giro(&self) -> Quat {
        Quat::from_rotation_y(self.guiniada) * Quat::from_rotation_x(self.cabeceo)
    }

    pub fn rumbo(&self) -> Vec3 {
        self.giro() * Vec3::NEG_Z
    }

    pub fn al_mundo(&self, punto: Vec3) -> Vec3 {
        self.lugar + self.giro() * punto
    }

    pub fn a_la_nave(&self, punto: Vec3) -> Vec3 {
        self.giro().inverse() * (punto - self.lugar)
    }

    pub fn girar_a_la_nave(&self, vector: Vec3) -> Vec3 {
        self.giro().inverse() * vector
    }

    pub fn vista(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.giro(), self.lugar).inverse()
    }

    pub fn traslado_desde(&self, antes: &Marco, recentrado: Vec2) -> Traslado {
        let deshace = self.giro().inverse();
        Traslado {
            giro: deshace * antes.giro(),
            paso: deshace * (antes.lugar - self.lugar),
            recentrado: -recentrado.extend(0.0),
        }
    }
}

impl Traslado {
    pub fn recentrado(&self) -> Vec2 {
        -self.recentrado.truncate()
    }

    pub fn fijo(&self, punto: Vec3) -> Vec3 {
        self.giro * punto + self.paso
    }

    pub fn solidario(&self, punto: Vec3) -> Vec3 {
        self.giro * punto + self.recentrado
    }

    pub fn girar(&self, vector: Vec3) -> Vec3 {
        self.giro * vector
    }
}

#[cfg(test)]
mod pruebas {
    use std::f32::consts::FRAC_PI_2;

    use glam::{Vec2, Vec3};

    use super::Marco;

    #[test]
    fn ir_al_mundo_y_volver_deja_el_punto_en_su_sitio() {
        let marco = Marco {
            lugar: Vec3::new(40.0, -3.0, 120.0),
            guiniada: 2.1,
            cabeceo: -0.4,
        };
        let punto = Vec3::new(5.0, 2.0, -80.0);
        assert!(
            marco
                .a_la_nave(marco.al_mundo(punto))
                .abs_diff_eq(punto, 1e-3)
        );
        assert!(
            marco
                .vista()
                .transform_point3(marco.al_mundo(punto))
                .abs_diff_eq(punto, 1e-3)
        );
    }

    #[test]
    fn lo_fijo_en_el_mundo_sigue_en_su_lugar_tras_girar_y_avanzar() {
        let antes = Marco::default();
        let despues = Marco {
            lugar: Vec3::new(1.0, 0.0, -4.0),
            guiniada: FRAC_PI_2,
            cabeceo: 0.2,
        };
        let traslado = despues.traslado_desde(&antes, Vec2::ZERO);
        let punto = Vec3::new(10.0, 4.0, -60.0);
        let en_el_mundo = antes.al_mundo(punto);
        let visto = traslado.fijo(punto);
        assert!(despues.al_mundo(visto).abs_diff_eq(en_el_mundo, 1e-3));
    }
}
