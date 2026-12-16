use glam::{Mat4, Vec3};

use super::{Arsenal, SALIDA_DEL_LASER, VELOCIDAD_DEL_LASER, linea_de_tiro};
use crate::juego::armas::TipoDeCanion;
use crate::juego::morro::Morro;
use crate::juego::sucesos::Suceso;

const CONVERGENCIA: f32 = 250.0;

pub struct Disparo {
    pub lugar: Vec3,
    pub morro: Morro,
    pub destino: Option<Vec3>,
    pub nave: Mat4,
}

impl Disparo {
    fn desde(&self, boca: Vec3, rapidez: f32) -> (Vec3, Vec3) {
        let salida = self.nave.transform_point3(boca);
        let convergencia = self
            .destino
            .unwrap_or_else(|| linea_de_tiro(self.lugar, self.morro).punto_a(CONVERGENCIA));
        let rumbo = (convergencia - salida).normalize_or(self.morro.rumbo());
        (salida, rumbo * rapidez)
    }
}

impl Arsenal {
    pub(super) fn disparar(
        &mut self,
        gatillo: bool,
        disparo: &Disparo,
        delta: f32,
        sucesos: &mut Vec<Suceso>,
    ) {
        let estaba_sobrecalentado = self.canion.esta_sobrecalentado();
        if let Some(lado) = self.canion.actualizar(gatillo, delta) {
            self.abrir_fuego(lado, disparo);
            if self.canion_prestado > 0.0 {
                let (salida, velocidad) =
                    trayectoria_asistida(disparo.lugar, disparo.morro, -lado, disparo.destino);
                self.laseres.lanzar(salida, velocidad);
                sucesos.push(Suceso::TiroDoble);
            }
            self.gatillo.contar_tiro();
            sucesos.push(self.equipo.canion().suceso());
        }
        if self.canion.esta_sobrecalentado() {
            self.gatillo.cancelar_la_rafaga();
        }
        if self.canion.esta_sobrecalentado() && !estaba_sobrecalentado {
            sucesos.push(Suceso::Sobrecalentamiento);
        }
    }

    fn abrir_fuego(&mut self, lado: f32, disparo: &Disparo) {
        let ficha = self.equipo.ficha();
        match ficha.canion {
            TipoDeCanion::Laser => {
                let (salida, velocidad) =
                    trayectoria_asistida(disparo.lugar, disparo.morro, lado, disparo.destino);
                self.laseres.lanzar(salida, velocidad);
            }
            TipoDeCanion::Rayo => self.equipo.pulsar_el_rayo(),
            tipo => {
                let rapidez = tipo.municion().rapidez;
                let con_todo = tipo.dispara_con_todo();
                for boca in ficha.bocas {
                    if con_todo || boca.x * lado >= 0.0 {
                        let (salida, velocidad) = disparo.desde(*boca, rapidez);
                        self.laseres.lanzar(salida, velocidad);
                    }
                }
            }
        }
    }
}

pub fn trayectoria_asistida(
    lugar: Vec3,
    morro: Morro,
    lado: f32,
    destino: Option<Vec3>,
) -> (Vec3, Vec3) {
    let salida = lugar + morro.orientacion() * (SALIDA_DEL_LASER * Vec3::new(lado, 1.0, 1.0));
    let convergencia = destino.unwrap_or_else(|| linea_de_tiro(lugar, morro).punto_a(CONVERGENCIA));
    let rumbo = (convergencia - salida).normalize_or(morro.rumbo());
    (salida, rumbo * VELOCIDAD_DEL_LASER)
}
