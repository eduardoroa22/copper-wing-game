use glam::{Mat4, Vec3};

use super::conducta::{DURACION_DEL_AVISO, Estado, Trillador};
use super::cuerpo::{COSTADOS, EJE_DEL_RODILLO, FAROS, OJO, asiento_del_nucleo};
use crate::motor::Resplandor;

const AMBAR: [f32; 4] = [1.0, 0.45, 0.08, 0.35];
const ROJO: [f32; 4] = [1.5, 0.1, 0.03, 0.6];
const BRASA: [f32; 4] = [1.5, 0.42, 0.05, 0.55];
const VAPOR: [f32; 4] = [0.75, 0.72, 0.7, 0.34];
const CENTRO_CLARO: [f32; 3] = [1.0, 0.85, 0.65];
const BOCANADAS: usize = 14;
const VIDA_DE_LA_BOCANADA: f32 = 1.5;
const SUBIDA_DEL_VAPOR: f32 = 17.0;
const CHISPAS_DEL_RODILLO: usize = 16;
const VIDA_DE_LA_CHISPA: f32 = 0.32;
const PARTE_MINIMA: f32 = 0.4;
const ENCAJE_DEL_CUERPO: (Vec3, f32) = (Vec3::new(0.0, 0.2543, 0.0), 1.002);
const ENCAJE_DEL_RODILLO: (Vec3, f32) = (Vec3::new(0.0, 0.014, -0.0085), 0.6315);
const ENCAJE_DEL_NUCLEO: (Vec3, f32) = (Vec3::new(0.0, -0.044, 0.0), 0.156);
const FURIA_PARA_CHISPEAR: f32 = 0.3;

#[derive(Clone, Copy)]
pub struct FormasDelTrillador {
    pub cuerpo: Mat4,
    pub rodillo: Mat4,
    pub nucleo: Mat4,
}

impl Trillador {
    pub fn formas(&self) -> FormasDelTrillador {
        let base = self.postura.forma();
        FormasDelTrillador {
            cuerpo: base * encaje(ENCAJE_DEL_CUERPO),
            rodillo: base
                * Mat4::from_translation(EJE_DEL_RODILLO)
                * Mat4::from_rotation_x(self.giro_del_rodillo)
                * encaje(ENCAJE_DEL_RODILLO),
            nucleo: base
                * Mat4::from_translation(asiento_del_nucleo(self.apertura))
                * encaje(ENCAJE_DEL_NUCLEO),
        }
    }

    pub fn furia(&self) -> f32 {
        match self.estado {
            Estado::Aviso => (self.tiempo / DURACION_DEL_AVISO).clamp(0.0, 1.0),
            Estado::Embestida => 1.0,
            _ => 0.0,
        }
    }

    pub fn senial_del_nucleo(&self) -> Option<Vec3> {
        self.nucleo_expuesto()
            .then(|| self.postura.nucleo(self.apertura))
    }

    pub fn brillos(&self, densidad: f32) -> Vec<Resplandor> {
        let mut brillos = Vec::new();
        self.encender_los_faros(&mut brillos);
        self.encender_los_costados(&mut brillos);
        if self.furia() > FURIA_PARA_CHISPEAR {
            self.soltar_chispas(segun(CHISPAS_DEL_RODILLO, densidad), &mut brillos);
        }
        if self.apertura > 0.0 {
            let pulso = 1.0 + 0.12 * (self.tiempo_total * 9.0).sin();
            let nucleo = self.postura.nucleo(self.apertura);
            brillos.push(
                Resplandor::redondo(nucleo, 11.0 * self.apertura * pulso, BRASA)
                    .con_nucleo(CENTRO_CLARO, 0.22),
            );
            self.soltar_vapor(segun(BOCANADAS, densidad), &mut brillos);
        }
        brillos
    }

    fn encender_los_faros(&self, brillos: &mut Vec<Resplandor>) {
        let furia = self.furia();
        let fuerza = if self.estado == Estado::Sobrecalentado {
            0.25
        } else {
            1.0
        };
        let color: [f32; 4] =
            std::array::from_fn(|canal| AMBAR[canal] + (ROJO[canal] - AMBAR[canal]) * furia);
        for (faro, radio) in [(FAROS[0], 4.5), (FAROS[1], 4.5), (OJO, 6.0)] {
            let lugar = self.postura.al_mundo(faro);
            brillos.push(
                Resplandor::redondo(lugar, radio * (1.0 + furia * 0.6), color)
                    .con_nucleo(CENTRO_CLARO, 0.25)
                    .atenuado(fuerza),
            );
        }
    }

    fn encender_los_costados(&self, brillos: &mut Vec<Resplandor>) {
        let Estado::Puas { lanzadas } = self.estado else {
            return;
        };
        let proximo = lanzadas as usize % COSTADOS.len();
        for (indice, costado) in COSTADOS.iter().enumerate() {
            let radio = if indice == proximo { 9.0 } else { 4.0 };
            brillos.push(
                Resplandor::redondo(self.postura.al_mundo(*costado), radio, ROJO)
                    .con_nucleo(CENTRO_CLARO, 0.3),
            );
        }
    }

    fn soltar_chispas(&self, cuantas: usize, brillos: &mut Vec<Resplandor>) {
        for indice in 0..cuantas {
            let (edad, semilla) = self.edad_de(indice, cuantas, VIDA_DE_LA_CHISPA);
            let ancho = (ruido(semilla) - 0.5) * 0.62;
            let altura = 0.05 + 0.1 * ruido(semilla + 3.7) + edad * 0.12;
            let local = Vec3::new(ancho, altura, 0.42 + edad * 0.22);
            brillos.push(
                Resplandor::redondo(self.postura.al_mundo(local), 1.3, BRASA)
                    .con_nucleo(CENTRO_CLARO, 0.5)
                    .atenuado(1.0 - edad),
            );
        }
    }

    fn soltar_vapor(&self, cuantas: usize, brillos: &mut Vec<Resplandor>) {
        let salida = self.postura.nucleo(self.apertura) + Vec3::Y * 3.0;
        for indice in 0..cuantas {
            let (edad, semilla) = self.edad_de(indice, cuantas, VIDA_DE_LA_BOCANADA);
            let deriva = Vec3::new(ruido(semilla) - 0.5, 0.0, ruido(semilla + 5.1) - 0.5) * 12.0;
            let lugar = salida + deriva * edad + Vec3::Y * SUBIDA_DEL_VAPOR * edad;
            let visible = (1.0 - edad) * self.apertura * (edad * 6.0).min(1.0);
            brillos.push(Resplandor::redondo(lugar, 2.5 + 6.5 * edad, VAPOR).atenuado(visible));
        }
    }

    fn edad_de(&self, indice: usize, cuantos: usize, vida: f32) -> (f32, f32) {
        let reloj = self.tiempo_total / vida + indice as f32 / cuantos as f32;
        (reloj.fract(), indice as f32 * 7.31 + reloj.floor() * 1.93)
    }
}

fn encaje((centro, lado): (Vec3, f32)) -> Mat4 {
    Mat4::from_translation(centro) * Mat4::from_scale(Vec3::splat(lado))
}

fn segun(cuantas: usize, densidad: f32) -> usize {
    let minimo = cuantas as f32 * PARTE_MINIMA;
    (cuantas as f32 * densidad).clamp(minimo, cuantas as f32) as usize
}

fn ruido(semilla: f32) -> f32 {
    ((semilla * 12.9898).sin() * 43_758.547).rem_euclid(1.0)
}
