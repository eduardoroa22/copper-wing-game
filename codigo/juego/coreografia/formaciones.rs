use glam::{Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Puesto {
    pub desplazamiento: Vec3,
    pub retraso: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Formacion {
    pub puestos: &'static [Puesto],
    pub giro: f32,
    pub tijera: f32,
}

const fn puesto(x: f32, y: f32, z: f32, retraso: f32) -> Puesto {
    Puesto {
        desplazamiento: Vec3::new(x, y, z),
        retraso,
    }
}

const fn quieta(puestos: &'static [Puesto]) -> Formacion {
    Formacion {
        puestos,
        giro: 0.0,
        tijera: 0.0,
    }
}

pub const EN_V: Formacion = quieta(&[
    puesto(0.0, 0.0, 0.0, 0.0),
    puesto(-5.0, 1.5, 5.0, 0.08),
    puesto(5.0, 1.5, 5.0, 0.08),
    puesto(-10.0, 3.0, 10.0, 0.16),
    puesto(10.0, 3.0, 10.0, 0.16),
]);

pub const EN_FILA: Formacion = quieta(&[
    puesto(0.0, 0.0, 0.0, 0.0),
    puesto(0.0, 0.0, 0.0, 0.35),
    puesto(0.0, 0.0, 0.0, 0.7),
    puesto(0.0, 0.0, 0.0, 1.05),
    puesto(0.0, 0.0, 0.0, 1.4),
]);

pub const EN_HELICE: Formacion = Formacion {
    puestos: &[
        puesto(4.5, 0.0, 0.0, 0.0),
        puesto(0.0, 4.5, 3.0, 0.12),
        puesto(-4.5, 0.0, 6.0, 0.24),
        puesto(0.0, -4.5, 9.0, 0.36),
    ],
    giro: 2.6,
    tijera: 0.0,
};

pub const EN_TIJERA: Formacion = Formacion {
    puestos: &[
        puesto(-8.0, 2.0, 0.0, 0.0),
        puesto(8.0, -2.0, 0.0, 0.0),
        puesto(-8.0, 2.0, 7.0, 0.2),
        puesto(8.0, -2.0, 7.0, 0.2),
    ],
    giro: 0.0,
    tijera: 1.8,
};

pub const DE_FRENTE: [Formacion; 5] = [
    quieta(&[
        puesto(0.0, 0.0, 0.0, 0.0),
        puesto(-3.8, 1.4, -3.5, 0.0),
        puesto(3.8, 1.4, -3.5, 0.0),
        puesto(-7.6, 2.8, -7.0, 0.0),
        puesto(7.6, 2.8, -7.0, 0.0),
    ]),
    quieta(&[
        puesto(4.5, 0.0, 0.0, 0.0),
        puesto(0.0, 4.5, -3.0, 0.0),
        puesto(-4.5, 0.0, -6.0, 0.0),
        puesto(0.0, -4.5, -9.0, 0.0),
    ]),
    quieta(&[
        puesto(0.0, 0.0, 0.0, 0.0),
        puesto(-5.0, 2.0, -7.0, 0.0),
        puesto(5.0, 2.0, -7.0, 0.0),
        puesto(-10.0, 4.0, -14.0, 0.0),
        puesto(10.0, 4.0, -14.0, 0.0),
    ]),
    quieta(&[
        puesto(-12.0, 0.0, 0.0, 0.0),
        puesto(-6.0, 0.0, 0.0, 0.0),
        puesto(0.0, 0.0, 0.0, 0.0),
        puesto(6.0, 0.0, 0.0, 0.0),
        puesto(12.0, 0.0, 0.0, 0.0),
    ]),
    quieta(&[
        puesto(-8.0, -6.0, 0.0, 0.0),
        puesto(-4.0, -3.0, -9.0, 0.0),
        puesto(0.0, 0.0, -18.0, 0.0),
        puesto(4.0, 3.0, -27.0, 0.0),
        puesto(8.0, 6.0, -36.0, 0.0),
    ]),
];

impl Formacion {
    pub fn desplazamiento(&self, puesto: &Puesto, tiempo: f32) -> Vec3 {
        let base = puesto.desplazamiento;
        let ancho = base.x * (self.tijera * tiempo).cos();
        let plano = Vec2::from_angle(self.giro * tiempo).rotate(Vec2::new(ancho, base.y));
        plano.extend(base.z)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{DE_FRENTE, EN_FILA, EN_HELICE, EN_TIJERA, EN_V};

    #[test]
    fn la_helice_gira_y_la_tijera_cambia_de_lado() {
        let puesto = EN_HELICE.puestos[0];
        let inicio = EN_HELICE.desplazamiento(&puesto, 0.0);
        let cuarto =
            EN_HELICE.desplazamiento(&puesto, std::f32::consts::FRAC_PI_2 / EN_HELICE.giro);
        assert!(inicio.x > 4.0 && cuarto.y > 4.0);
        let izquierda = EN_TIJERA.puestos[0];
        let cruzado = EN_TIJERA.desplazamiento(&izquierda, std::f32::consts::PI / EN_TIJERA.tijera);
        assert!(EN_TIJERA.desplazamiento(&izquierda, 0.0).x < 0.0 && cruzado.x > 0.0);
    }

    #[test]
    fn las_formaciones_quietas_no_se_deforman() {
        for formacion in [EN_V, EN_FILA].into_iter().chain(DE_FRENTE) {
            for puesto in formacion.puestos {
                let lugar = formacion.desplazamiento(puesto, 3.7);
                assert!(lugar.abs_diff_eq(puesto.desplazamiento, 1e-5));
            }
        }
    }
}
