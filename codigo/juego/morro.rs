use std::f32::consts::PI;

use glam::{EulerRot, Quat, Vec2, Vec3};

pub const GIRO_MAXIMO: Vec2 = Vec2::new(28.0 * PI / 180.0, 22.0 * PI / 180.0);
const DESVIO_EXTRA_MAXIMO: Vec2 = Vec2::new(10.0 * PI / 180.0, 8.0 * PI / 180.0);
const EXPONENTE_DE_LA_RESPUESTA: f32 = 2.0;
const TIEMPO_AL_GIRAR: f32 = 0.18;
const TIEMPO_AL_VOLVER: f32 = 0.35;
pub const SENSIBILIDAD_MINIMA: f32 = 0.5;
pub const SENSIBILIDAD_MAXIMA: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Morro {
    angulos: Vec2,
    sensibilidad: f32,
}

impl Default for Morro {
    fn default() -> Self {
        Self {
            angulos: Vec2::ZERO,
            sensibilidad: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineaDeTiro {
    pub origen: Vec3,
    pub rumbo: Vec3,
}

impl Morro {
    pub fn actualizar(&mut self, mando: Vec2, desvio: Vec2, delta: f32) {
        let unidad = Vec2::ONE;
        let deseados = curvar(cuadrar(mando).clamp(-unidad, unidad)) * GIRO_MAXIMO
            + desvio.clamp(-unidad, unidad) * DESVIO_EXTRA_MAXIMO;
        let tiempo = delta * self.sensibilidad;
        self.angulos = Vec2::new(
            acercar_angulo(self.angulos.x, deseados.x, GIRO_MAXIMO.x, tiempo),
            acercar_angulo(self.angulos.y, deseados.y, GIRO_MAXIMO.y, tiempo),
        );
    }

    pub fn fijar_sensibilidad(&mut self, sensibilidad: f32) {
        self.sensibilidad = sensibilidad.clamp(SENSIBILIDAD_MINIMA, SENSIBILIDAD_MAXIMA);
    }

    pub fn angulos(&self) -> Vec2 {
        self.angulos
    }

    pub fn giro_relativo(&self) -> Vec2 {
        (self.angulos / GIRO_MAXIMO).clamp(-Vec2::ONE, Vec2::ONE)
    }

    pub fn orientacion(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, -self.angulos.x, self.angulos.y, 0.0)
    }

    pub fn rumbo(&self) -> Vec3 {
        self.orientacion() * Vec3::NEG_Z
    }

    pub fn desvio_por_metro(&self) -> Vec2 {
        let rumbo = self.rumbo();
        rumbo.truncate() / -rumbo.z
    }
}

impl LineaDeTiro {
    pub fn punto_a(&self, profundidad: f32) -> Vec3 {
        self.origen + self.rumbo * (profundidad / -self.rumbo.z)
    }
}

#[cfg(test)]
pub fn mando_para_apuntar(desvio_por_metro: Vec2) -> Vec2 {
    let guiniada = desvio_por_metro.x.atan();
    let cabeceo = (desvio_por_metro.y * guiniada.cos()).atan();
    let curvado = (Vec2::new(guiniada, cabeceo) / GIRO_MAXIMO).clamp(-Vec2::ONE, Vec2::ONE);
    let cuadrado = descurvar(curvado);
    let largo = cuadrado.length();
    if largo <= f32::EPSILON {
        return Vec2::ZERO;
    }
    cuadrado * cuadrado.abs().max_element() / largo
}

fn curvar(mando: Vec2) -> Vec2 {
    mando.abs().powf(EXPONENTE_DE_LA_RESPUESTA) * mando.signum()
}

#[cfg(test)]
fn descurvar(giro: Vec2) -> Vec2 {
    giro.abs().powf(EXPONENTE_DE_LA_RESPUESTA.recip()) * giro.signum()
}

fn cuadrar(mando: Vec2) -> Vec2 {
    let mayor = mando.abs().max_element();
    if mayor <= f32::EPSILON {
        return Vec2::ZERO;
    }
    mando * mando.length() / mayor
}

fn acercar_angulo(actual: f32, deseado: f32, tope: f32, delta: f32) -> f32 {
    let vuelve = deseado.abs() < actual.abs() && deseado * actual >= 0.0;
    let tiempo = if vuelve {
        TIEMPO_AL_VOLVER
    } else {
        TIEMPO_AL_GIRAR
    };
    let paso = tope / tiempo * delta;
    actual + (deseado - actual).clamp(-paso, paso)
}

#[cfg(test)]
mod pruebas {
    use super::{GIRO_MAXIMO, LineaDeTiro, Morro, mando_para_apuntar};
    use glam::{Vec2, Vec3};

    const CUADRO: f32 = 1.0 / 60.0;

    fn girar(morro: &mut Morro, mando: Vec2, segundos: f32) {
        for _ in 0..(segundos / CUADRO).round() as u32 {
            morro.actualizar(mando, Vec2::ZERO, CUADRO);
        }
    }

    #[test]
    fn el_morro_llega_al_tope_en_menos_de_dos_decimas() {
        let mut morro = Morro::default();
        girar(&mut morro, Vec2::new(1.0, 1.0), 0.1);
        let a_medias = morro.giro_relativo();
        assert!(a_medias.min_element() > 0.4 && a_medias.max_element() < 0.7);
        girar(&mut morro, Vec2::new(1.0, 1.0), 0.1);
        assert!(morro.giro_relativo().min_element() > 0.999);
        assert!(morro.angulos().cmple(GIRO_MAXIMO + 1e-5).all());
        let rumbo = morro.rumbo();
        assert!(rumbo.x > 0.4 && rumbo.y > 0.3 && rumbo.z < -0.7);
    }

    #[test]
    fn la_palanca_a_medias_gira_poco_el_morro() {
        let mut morro = Morro::default();
        girar(&mut morro, Vec2::new(0.5, 0.0), 0.5);
        assert!((morro.giro_relativo().x - 0.25).abs() < 1e-3);
    }

    #[test]
    fn al_soltar_vuelve_recto_mas_despacio_que_al_girar() {
        let mut morro = Morro::default();
        girar(&mut morro, Vec2::new(-1.0, -1.0), 0.4);
        girar(&mut morro, Vec2::ZERO, 0.15);
        assert!(morro.giro_relativo().x < -0.2);
        girar(&mut morro, Vec2::ZERO, 0.35);
        assert!(morro.giro_relativo().abs().max_element() < 0.06);
        girar(&mut morro, Vec2::ZERO, 0.5);
        assert!(morro.rumbo().abs_diff_eq(Vec3::NEG_Z, 1e-3));
    }

    #[test]
    fn la_sensibilidad_cambia_lo_rapido_que_gira_el_morro() {
        let mut suave = Morro::default();
        suave.fijar_sensibilidad(0.5);
        let mut rapido = Morro::default();
        rapido.fijar_sensibilidad(9.0);
        girar(&mut suave, Vec2::X, 0.2);
        girar(&mut rapido, Vec2::X, 0.1);
        assert!((suave.giro_relativo().x - 0.55).abs() < 0.05);
        assert!(rapido.giro_relativo().x > 0.8);
        girar(&mut rapido, Vec2::X, 0.05);
        assert!(rapido.giro_relativo().x > 0.999);
    }

    #[test]
    fn el_desvio_extra_suma_por_encima_del_tope() {
        let mut morro = Morro::default();
        for _ in 0..60 {
            morro.actualizar(Vec2::X, Vec2::X, CUADRO);
        }
        assert!(morro.angulos().x > GIRO_MAXIMO.x + 0.1);
    }

    #[test]
    fn en_diagonal_el_morro_gira_del_todo_en_los_dos_ejes() {
        let mut morro = Morro::default();
        girar(&mut morro, Vec2::new(-1.0, 1.0).normalize(), 0.5);
        assert!(
            morro
                .giro_relativo()
                .abs_diff_eq(Vec2::new(-1.0, 1.0), 1e-3)
        );
    }

    #[test]
    fn la_linea_pasa_por_el_punto_que_se_apunta() {
        let deseado = Vec2::new(0.2, -0.1);
        let mut morro = Morro::default();
        girar(&mut morro, mando_para_apuntar(deseado), 1.0);
        assert!(morro.desvio_por_metro().abs_diff_eq(deseado, 1e-3));
        let linea = LineaDeTiro {
            origen: Vec3::new(3.0, 1.0, 0.0),
            rumbo: morro.rumbo(),
        };
        let punto = linea.punto_a(100.0);
        assert!(punto.abs_diff_eq(Vec3::new(23.0, -9.0, -100.0), 0.1));
    }
}
