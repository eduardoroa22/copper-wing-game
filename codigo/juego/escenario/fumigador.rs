use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Quat, Vec3};

const TAMANIO: f32 = 16.0;
const BOQUILLAS: Vec3 = Vec3::new(0.0, -0.27, 0.12);
const FARO: Vec3 = Vec3::new(0.0, -0.1, 0.46);
pub const RADIO_DEL_FUMIGADOR: f32 = 0.4 * TAMANIO;

pub fn forma_del_fumigador(posicion: Vec3, sentido: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(TAMANIO), giro(sentido), posicion)
}

pub fn boquillas_del_fumigador(posicion: Vec3, sentido: f32) -> Vec3 {
    posicion + giro(sentido) * (BOQUILLAS * TAMANIO)
}

pub fn faro_del_fumigador(posicion: Vec3, sentido: f32) -> Vec3 {
    posicion + giro(sentido) * (FARO * TAMANIO)
}

fn giro(sentido: f32) -> Quat {
    Quat::from_rotation_y(FRAC_PI_2 * sentido.signum())
}

#[cfg(test)]
mod pruebas {
    use super::{boquillas_del_fumigador, faro_del_fumigador, forma_del_fumigador};
    use glam::Vec3;

    #[test]
    fn la_nariz_apunta_hacia_donde_vuela_y_rocia_por_debajo() {
        for sentido in [1.0, -1.0] {
            let nariz = forma_del_fumigador(Vec3::ZERO, sentido).transform_point3(Vec3::Z * 0.5);
            assert!(nariz.x * sentido > 6.0);
            assert!(boquillas_del_fumigador(Vec3::ZERO, sentido).y < -3.0);
            assert!(faro_del_fumigador(Vec3::ZERO, sentido).x * sentido > 6.0);
        }
    }
}
