use std::f32::consts::FRAC_PI_2;

use glam::Mat4;

use super::mallas_de_enemigos::{escudo_de_empacadora, mina_de_espinas};
use crate::motor::{Almacen, IdModelo, ruta_de_modelo};
use crate::utilidades::Resultado;

const COLOR_DE_LA_PACA: [u8; 3] = [196, 160, 70];
const COLOR_DEL_TALLO: [u8; 3] = [58, 60, 66];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Registro {
    pub archivo: &'static str,
    pub giro: f32,
    pub provisional: &'static str,
    pub giro_provisional: f32,
}

pub const DESGRANADORA: Registro = Registro {
    archivo: "desgranadora.glb",
    giro: 0.0,
    provisional: "segador.glb",
    giro_provisional: 0.0,
};

pub const EMPACADORA: Registro = Registro {
    archivo: "empacadora.glb",
    giro: 0.0,
    provisional: "trillador.glb",
    giro_provisional: 0.0,
};

pub const TOLVA: Registro = Registro {
    archivo: "tolva.glb",
    giro: -FRAC_PI_2,
    provisional: "fumigador.glb",
    giro_provisional: 0.0,
};

pub const TRASPLANTADORA: Registro = Registro {
    archivo: "trasplantadora.glb",
    giro: 0.0,
    provisional: "empacadora.glb",
    giro_provisional: 0.0,
};

pub const ACHICADORA: Registro = Registro {
    archivo: "achicadora.glb",
    giro: 0.0,
    provisional: "silo_flotante.glb",
    giro_provisional: 0.0,
};

pub const DRENADORA: Registro = Registro {
    archivo: "drenadora.glb",
    giro: 0.0,
    provisional: "cosechadora.glb",
    giro_provisional: 0.0,
};

pub const BOCA_DE_MANGUERA: Registro = Registro {
    archivo: "drenadora_boca.glb",
    giro: 0.0,
    provisional: "segador.glb",
    giro_provisional: 0.0,
};

#[derive(Clone, Copy)]
pub struct ModeloAjustado {
    pub id: IdModelo,
    pub ajuste: Mat4,
}

#[derive(Clone, Copy)]
pub struct ModelosDeEnemigos {
    pub desgranadora: ModeloAjustado,
    pub empacadora: ModeloAjustado,
    pub tolva: ModeloAjustado,
    pub paca: IdModelo,
    pub escudo: IdModelo,
    pub mina: IdModelo,
    pub tallo: IdModelo,
    pub trasplantadora: ModeloAjustado,
    pub achicadora: ModeloAjustado,
    pub drenadora: ModeloAjustado,
    pub boca_de_manguera: ModeloAjustado,
}

impl Registro {
    pub fn elegir(&self, existe: impl Fn(&str) -> bool) -> (&'static str, f32) {
        if existe(self.archivo) {
            (self.archivo, self.giro)
        } else {
            (self.provisional, self.giro_provisional)
        }
    }

    fn cargar(&self, almacen: &mut Almacen) -> Resultado<ModeloAjustado> {
        let (archivo, giro) = self.elegir(|archivo| ruta_de_modelo(archivo).exists());
        let id = match almacen.cargar_modelo(archivo) {
            Ok(id) => id,
            Err(_) if archivo == self.archivo => {
                return self.cargar_provisional(almacen);
            }
            Err(fallo) => return Err(fallo),
        };
        Ok(ModeloAjustado {
            id,
            ajuste: Mat4::from_rotation_y(giro),
        })
    }

    fn cargar_provisional(&self, almacen: &mut Almacen) -> Resultado<ModeloAjustado> {
        Ok(ModeloAjustado {
            id: almacen.cargar_modelo(self.provisional)?,
            ajuste: Mat4::from_rotation_y(self.giro_provisional),
        })
    }
}

impl ModelosDeEnemigos {
    pub fn cargar(almacen: &mut Almacen) -> Resultado<Self> {
        Ok(Self {
            desgranadora: DESGRANADORA.cargar(almacen)?,
            empacadora: EMPACADORA.cargar(almacen)?,
            tolva: TOLVA.cargar(almacen)?,
            paca: almacen.crear_caja(COLOR_DE_LA_PACA),
            escudo: almacen.crear_malla(&escudo_de_empacadora()),
            mina: almacen.crear_malla(&mina_de_espinas()),
            tallo: almacen.crear_caja(COLOR_DEL_TALLO),
            trasplantadora: TRASPLANTADORA.cargar(almacen)?,
            achicadora: ACHICADORA.cargar(almacen)?,
            drenadora: DRENADORA.cargar(almacen)?,
            boca_de_manguera: BOCA_DE_MANGUERA.cargar(almacen)?,
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::{
        ACHICADORA, BOCA_DE_MANGUERA, DESGRANADORA, DRENADORA, EMPACADORA, TOLVA, TRASPLANTADORA,
    };
    use crate::motor::{DatosModelo, ruta_de_modelo};
    use glam::{Mat4, Vec3};

    #[test]
    fn si_falta_el_modelo_se_usa_uno_provisional_que_carga() {
        for registro in [
            DESGRANADORA,
            EMPACADORA,
            TOLVA,
            TRASPLANTADORA,
            ACHICADORA,
            DRENADORA,
            BOCA_DE_MANGUERA,
        ] {
            let (archivo, giro) = registro.elegir(|_| false);
            assert_eq!(archivo, registro.provisional);
            assert_eq!(giro, registro.giro_provisional);
            assert!(DatosModelo::desde_archivo(&ruta_de_modelo(archivo)).is_ok());
            let (elegido, _) = registro.elegir(|archivo| ruta_de_modelo(archivo).exists());
            assert!(DatosModelo::desde_archivo(&ruta_de_modelo(elegido)).is_ok());
        }
    }

    #[test]
    fn la_tolva_gira_su_frente_hacia_donde_avanza() {
        let frente = Mat4::from_rotation_y(TOLVA.giro).transform_vector3(Vec3::X);
        assert!(frente.abs_diff_eq(Vec3::Z, 1e-5));
    }
}
